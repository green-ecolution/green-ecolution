import type { ComponentType } from 'react'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { screen, waitFor } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { QueryClient } from '@tanstack/react-query'
import type { z } from 'zod'
import { modulesQuery } from '@green-ecolution/module-kit/api/queries'
import { server } from '@green-ecolution/module-kit/testing/mocks/server'
import type { Permissions } from '@green-ecolution/module-kit/lib/auth/permissions'
import { renderInRouter } from '@green-ecolution/module-kit/testing/router'
import { listRequests, treeHandlers } from '../../../testing/trees'
import { activateModules, answerChoreStates } from '../../../testing/probeTask'

type Search = Record<string, unknown>
interface SearchUpdate {
  search: (prev: Search) => Search
  replace?: boolean
}

const { searchMock, navigate } = vi.hoisted(() => {
  const searchMock: { current: Search } = { current: { page: 1 } }
  return { searchMock, navigate: vi.fn((_: unknown) => Promise.resolve()) }
})

// The page reads search and navigation from its own route; the generated
// route tree is not loaded here, so the route object hands back test doubles.
vi.mock('@tanstack/react-router', async () => {
  const actual =
    await vi.importActual<typeof import('@tanstack/react-router')>('@tanstack/react-router')
  return {
    ...actual,
    getRouteApi: () => ({ useSearch: () => searchMock.current, useNavigate: () => navigate }),
    createFileRoute: () => (options: Record<string, unknown>) => ({
      options,
      useSearch: () => searchMock.current,
      useNavigate: () => navigate,
    }),
  }
})

vi.stubEnv('VITE_AUTH_BYPASS', 'true')

vi.mock('@green-ecolution/module-kit/modules/registry', async () => {
  const { probeTreeTask } = await import('../../../testing/probeTask')
  return {
    sortManifests: (manifests: unknown[]) => manifests,
    moduleManifests: [probeTreeTask()],
  }
})

const permissions = vi.fn((): Permissions => new Set<string>())
vi.mock('@green-ecolution/module-kit/lib/auth/usePermissions', () => ({
  usePermissions: () => permissions(),
}))

const { Route, PER_PAGE } = await import('./index')
const Trees = Route.options.component as ComponentType

const parseSearch = (input: Search) =>
  (Route.options.validateSearch as unknown as z.ZodType<Search>).parse(input)

const loaderDeps = Route.options.loaderDeps as unknown as (opts: { search: Search }) => Search

const lastSearchUpdate = (prev: Search) => {
  const call = navigate.mock.lastCall?.[0] as SearchUpdate
  return call.search(prev)
}

// The loader runs after the module guard; it waits for the modules itself before it sorts.
const runLoader = async (deps: Search, queryClient = new QueryClient()) => {
  const loader = Route.options.loader as (ctx: {
    deps: Search
    context: { queryClient: QueryClient }
  }) => Promise<void>
  await loader({ deps: parseSearch(deps), context: { queryClient } })
  await waitFor(() => expect(listRequests.length).toBeGreaterThan(0))
}

describe('/trees list', { timeout: 20_000 }, () => {
  beforeEach(() => {
    navigate.mockClear()
    listRequests.length = 0
    searchMock.current = { page: 1 }
    permissions.mockReturnValue(new Set(['tree:read']))
    server.use(...treeHandlers)
    activateModules()
  })

  it('renders a card per tree with its species and planting year', async () => {
    renderInRouter(<Trees />)
    expect(await screen.findByText('T-0042')).toBeInTheDocument()
    expect(screen.getByText('T-0043')).toBeInTheDocument()
    expect(screen.getByText('Quercus robur')).toBeInTheDocument()
    expect(screen.getByText('2019')).toBeInTheDocument()
  })

  it('a_list_without_irrigation_shows_no_status_cluster_filter_or_sort', async () => {
    const stateRequests = answerChoreStates(() => ({}))
    const user = userEvent.setup()
    renderInRouter(<Trees />)
    await screen.findByText('T-0042')

    expect(screen.queryByRole('button', { name: /^Status/ })).not.toBeInTheDocument()
    expect(screen.queryByRole('button', { name: /^Gruppe/ })).not.toBeInTheDocument()
    expect(screen.queryByText(/Bewässerung/)).not.toBeInTheDocument()
    expect(screen.queryByText(/chore:/)).not.toBeInTheDocument()
    expect(screen.getByRole('button', { name: /^Sensor/ })).toBeInTheDocument()
    expect(screen.getByRole('button', { name: /^Pflanzjahr/ })).toBeInTheDocument()

    await user.click(screen.getByRole('button', { name: /Baumnummer/ }))
    const sorts = await screen.findAllByRole('menuitemradio')
    expect(sorts.map((item) => item.textContent)).toEqual([
      'Baumnummer',
      'Baumart',
      'Pflanzjahr',
      'Aufsteigend',
      'Absteigend',
    ])
    expect(stateRequests).toEqual([])
  })

  it('a_list_with_the_probe_task_shows_its_badge_sort_and_filter', async () => {
    activateModules('chore')
    answerChoreStates((ids) => Object.fromEntries(ids.map((id) => [id, { status: 'late' }])))
    searchMock.current = { page: 1, 'chore.status': ['late'], sort: 'chore.due', order: 'desc' }
    const user = userEvent.setup()
    renderInRouter(<Trees />)

    expect(await screen.findAllByText('chore:late')).toHaveLength(2)
    await waitFor(() =>
      expect(
        listRequests.some(
          (params) =>
            params.getAll('chore.status').join() === 'late' &&
            params.get('sort') === 'chore.due' &&
            params.get('order') === 'desc',
        ),
      ).toBe(true),
    )

    await user.click(screen.getByRole('button', { name: /Fälligkeit/ }))
    const sorts = await screen.findAllByRole('menuitemradio')
    expect(sorts.map((item) => item.textContent)).toContain('Fälligkeit')
    await user.keyboard('{Escape}')

    await user.click(screen.getByRole('button', { name: /Status der Aufgabe/ }))
    await user.click(await screen.findByRole('option', { name: /In Ordnung/ }))
    await waitFor(() => expect(navigate).toHaveBeenCalled())
    expect(lastSearchUpdate({ page: 3 })).toEqual({
      page: 1,
      'chore.status': ['late', 'ok'],
    })
  })

  it('writes a chosen sort and direction to the URL', async () => {
    const user = userEvent.setup()
    renderInRouter(<Trees />)
    await screen.findByText('T-0042')

    await user.click(screen.getByRole('button', { name: /Baumnummer/ }))
    await user.click(await screen.findByRole('menuitemradio', { name: 'Baumart' }))

    expect(lastSearchUpdate({ page: 4 })).toEqual({ page: 1, sort: 'species', order: 'asc' })
  })

  it('writes the chosen sensor filter to the URL as a boolean', async () => {
    const user = userEvent.setup()
    renderInRouter(<Trees />)
    await screen.findByText('T-0042')

    await user.click(screen.getByRole('button', { name: /^Sensor/ }))
    await user.click(await screen.findByRole('option', { name: /Mit Sensor/ }))

    await waitFor(() => expect(navigate).toHaveBeenCalled())
    expect(lastSearchUpdate({ page: 2 })).toEqual({ page: 1, hasSensor: true })
  })

  it('writes the chosen planting years to the URL as numbers', async () => {
    const user = userEvent.setup()
    renderInRouter(<Trees />)
    await screen.findByText('T-0042')

    await user.click(screen.getByRole('button', { name: /^Pflanzjahr/ }))
    await user.click(await screen.findByRole('option', { name: /2019/ }))

    await waitFor(() => expect(navigate).toHaveBeenCalled())
    expect(lastSearchUpdate({ page: 2 })).toEqual({ page: 1, plantingYears: [2019] })
  })

  it('sends the sort of an inactive task as the default sort', async () => {
    searchMock.current = { page: 1, sort: 'chore.due' }
    renderInRouter(<Trees />)
    await screen.findByText('T-0042')

    expect(listRequests.length).toBeGreaterThan(0)
    expect(listRequests.every((params) => !params.has('sort'))).toBe(true)
  })

  describe('loader', () => {
    const dotted = (params: URLSearchParams) =>
      [...params.keys()].filter((key) => key.includes('.'))

    it('sends neither filter nor sort of an inactive task', async () => {
      await runLoader({ page: 1, 'chore.status': ['late'], sort: 'chore.due' })

      expect(listRequests.flatMap(dotted)).toEqual([])
      expect(listRequests.every((params) => !params.has('sort'))).toBe(true)
    })

    it('waits for the modules before it keeps the sort of an active task', async () => {
      activateModules('chore')
      const queryClient = new QueryClient()
      expect(queryClient.getQueryData(modulesQuery().queryKey)).toBeUndefined()

      await runLoader({ page: 1, 'chore.status': ['late'], sort: 'chore.due' }, queryClient)

      expect(listRequests.map((params) => params.get('sort'))).toContain('chore.due')
      expect(listRequests.map((params) => params.getAll('chore.status').join())).toContain('late')
    })
  })

  it('writes the search term to the URL', async () => {
    const user = userEvent.setup()
    renderInRouter(<Trees />)
    await screen.findByText('T-0042')

    await user.type(screen.getByRole('searchbox', { name: /Bäume durchsuchen/ }), 'Tilia')

    await waitFor(() => expect(lastSearchUpdate({ page: 2 })).toEqual({ page: 1, q: 'Tilia' }))
  })

  it('offers creating a tree on the map only with tree:create', async () => {
    const { unmount } = renderInRouter(<Trees />)
    await screen.findByText('T-0042')
    expect(screen.queryByRole('link', { name: /Neuen Baum erstellen/ })).not.toBeInTheDocument()
    unmount()

    permissions.mockReturnValue(new Set(['tree:read', 'tree:create']))
    renderInRouter(<Trees />)
    expect(await screen.findByRole('link', { name: /Neuen Baum erstellen/ })).toHaveAttribute(
      'href',
      '/map/trees/new',
    )
  })

  it('shows the filtered empty state for a search without a match', async () => {
    searchMock.current = { page: 1, q: 'nichts' }
    renderInRouter(<Trees />)

    expect(await screen.findByText('Kein Baum passt zu diesen Filtern.')).toBeInTheDocument()
    expect(screen.queryByText('Es ist noch kein Baum erfasst.')).not.toBeInTheDocument()
  })

  it('resets its own and the contributed filters together', async () => {
    activateModules('chore')
    answerChoreStates(() => ({}))
    searchMock.current = {
      page: 1,
      q: 'nichts',
      hasSensor: true,
      plantingYears: [2012],
      'chore.status': ['late'],
    }
    const user = userEvent.setup()
    renderInRouter(<Trees />)

    expect(await screen.findByText('Kein Baum passt zu diesen Filtern.')).toBeInTheDocument()
    await user.click(screen.getAllByRole('button', { name: /Filter zurücksetzen/ })[0])
    expect(lastSearchUpdate(searchMock.current)).toEqual({
      page: 1,
      q: undefined,
      hasSensor: undefined,
      plantingYears: undefined,
      'chore.status': undefined,
    })
  })

  describe('search', () => {
    it('parses page, query, own filters and order, and defaults what is broken', () => {
      expect(
        parseSearch({
          page: 2,
          q: 'Quercus',
          hasSensor: false,
          plantingYears: [2020],
          order: 'desc',
        }),
      ).toEqual({ page: 2, q: 'Quercus', hasSensor: false, plantingYears: [2020], order: 'desc' })
      expect(parseSearch({ page: 'x', order: 'sideways' })).toEqual({ page: 1 })
    })

    it('keeps the sorts and filters of tasks in the URL', () => {
      expect(parseSearch({ sort: 'chore.due', 'chore.status': ['late'] })).toMatchObject({
        page: 1,
        sort: 'chore.due',
        'chore.status': ['late'],
      })
    })

    it('passes the search through loaderDeps', () => {
      const search = parseSearch({ page: 3, q: 'Tilia', plantingYears: [2018] })
      expect(loaderDeps({ search })).toEqual({ page: 3, q: 'Tilia', plantingYears: [2018] })
    })
  })

  it('sends no irrigation key the list no longer knows, and pages by 25', async () => {
    searchMock.current = { page: 1, wateringStatuses: ['bad'], hasCluster: true, clusterIds: ['c'] }
    renderInRouter(<Trees />)
    await screen.findByText('T-0042')

    const [params] = listRequests
    expect(params.get('per_page')).toBe(String(PER_PAGE))
    expect(PER_PAGE).toBe(25)
    for (const key of ['watering_status', 'has_cluster', 'cluster_id', 'wateringStatuses']) {
      expect(params.has(key)).toBe(false)
    }
  })
})
