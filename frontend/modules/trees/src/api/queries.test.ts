import { beforeEach, describe, expect, it, vi } from 'vitest'
import { QueryClient } from '@tanstack/react-query'
import { server } from '@green-ecolution/module-kit/testing/mocks/server'
import { listRequests, markerRequests, TREE_FIRST_ID, treeHandlers } from '../testing/trees'
import { treeQueries } from './queries'

vi.stubEnv('VITE_AUTH_BYPASS', 'true')

const bbox = { swLat: 54.7, swLng: 9.4, neLat: 54.8, neLng: 9.5 }

describe('treeQueries', () => {
  beforeEach(() => {
    listRequests.length = 0
    markerRequests.length = 0
    server.use(...treeHandlers)
  })

  it('keys the list by its parameters and contributed filters', () => {
    expect(treeQueries.list({ page: 2, q: 'Eiche' }).queryKey).toEqual([
      'trees',
      'list',
      { page: 2, q: 'Eiche' },
    ])
    expect(treeQueries.list().queryKey).toEqual(['trees', 'list', {}])
  })

  it('sends its own and the contributed filters and sort to the list endpoint', async () => {
    await new QueryClient().fetchQuery(
      treeQueries.list({
        page: 1,
        perPage: 25,
        q: 'eiche',
        hasSensor: true,
        plantingYear: [2012, 2019],
        sort: 'chore.due',
        order: 'desc',
        filters: { 'chore.status': ['late', 'ok'] },
      }),
    )

    const [params] = listRequests
    expect(params.get('q')).toBe('eiche')
    expect(params.get('per_page')).toBe('25')
    expect(params.get('has_sensor')).toBe('true')
    expect(params.getAll('planting_year')).toEqual(['2012', '2019'])
    expect(params.get('sort')).toBe('chore.due')
    expect(params.get('order')).toBe('desc')
    expect(params.getAll('chore.status')).toEqual(['late', 'ok'])
  })

  it('keys a tree under its own root', () => {
    expect(treeQueries.detail(TREE_FIRST_ID).queryKey).toEqual(['tree', TREE_FIRST_ID])
  })

  it('loads one tree', async () => {
    const tree = await new QueryClient().fetchQuery(treeQueries.detail(TREE_FIRST_ID))
    expect(tree.number).toBe('T-0042')
  })

  it('asks for the markers of the viewport with the map filters of tasks', async () => {
    const { data } = await new QueryClient().fetchQuery(
      treeQueries.markers({ bbox, filters: { 'chore.status': ['late'] } }),
    )

    expect(data.map(({ number }) => number)).toEqual(['T-0042', 'T-0043'])
    const [params] = markerRequests
    expect(params.get('bbox')).toBe('54.70000,9.40000,54.80000,9.50000')
    expect(params.getAll('chore.status')).toEqual(['late'])
    expect(params.has('watering_status')).toBe(false)
  })

  it('pages through the search for a picker', async () => {
    const result = await new QueryClient().fetchInfiniteQuery(treeQueries.search('tilia'))
    expect(result.pages[0].data.map(({ number }) => number)).toEqual(['T-0043'])
    expect(listRequests[0].get('q')).toBe('tilia')
  })
})
