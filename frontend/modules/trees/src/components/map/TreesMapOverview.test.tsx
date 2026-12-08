import { beforeEach, describe, expect, it, vi } from 'vitest'
import { screen, waitFor } from '@testing-library/react'
import { http, HttpResponse } from 'msw'
import type { MapColoring } from '@green-ecolution/module-kit/components/map-gl/coloring'
import type { MapPoint } from '@green-ecolution/module-kit/components/map-gl/layers/usePointLayer'
import { server } from '@green-ecolution/module-kit/testing/mocks/server'
import { API_BASE } from '@green-ecolution/module-kit/testing/api'
import { renderInRouter } from '@green-ecolution/module-kit/testing/router'
import { markerRequests, TREE_FIRST_ID, TREE_SECOND_ID, treeHandlers } from '../../testing/trees'
import { activateModules } from '../../testing/probeTask'
import { neutralColoring } from '../../lib/mapStyle'

vi.stubEnv('VITE_AUTH_BYPASS', 'true')

interface LayerOptions {
  id: string
  points: MapPoint[]
  coloring: MapColoring
  minZoom?: number
}

const { layerCalls, zoom, mapSearch } = vi.hoisted(() => ({
  layerCalls: [] as unknown[],
  zoom: { current: 18 },
  mapSearch: { current: {} },
}))

vi.mock('@green-ecolution/module-kit/components/map-gl/layers/usePointLayer', () => ({
  usePointLayer: (options: unknown) => layerCalls.push(options),
}))
vi.mock('@green-ecolution/module-kit/components/map-gl/MapBackgroundClick', () => ({
  default: () => null,
}))
vi.mock('@green-ecolution/module-kit/components/map-gl/hooks/useViewportBBox', () => ({
  default: () => ({ swLat: 54, swLng: 9, neLat: 55, neLng: 10 }),
}))
vi.mock('@green-ecolution/module-kit/components/map-gl/useMapView', async (importOriginal) => ({
  ...(await importOriginal<object>()),
  useMapZoom: () => zoom.current,
}))
vi.mock('../../lib/mapSearch', () => ({ useTreesMapSearch: () => ({}) }))
vi.mock('@tanstack/react-router', async (importOriginal) => ({
  ...(await importOriginal<object>()),
  useSearch: () => mapSearch.current,
}))

vi.mock('@green-ecolution/module-kit/modules/registry', async () => {
  const { probeTreeTask } = await import('../../testing/probeTask')
  return {
    sortManifests: (manifests: unknown[]) => manifests,
    moduleManifests: [probeTreeTask()],
  }
})

const { default: TreesMapOverview } = await import('./TreesMapOverview')

const lastLayer = () => layerCalls[layerCalls.length - 1] as LayerOptions

describe('TreesMapOverview', () => {
  beforeEach(() => {
    layerCalls.length = 0
    markerRequests.length = 0
    zoom.current = 18
    mapSearch.current = {}
    server.use(...treeHandlers)
  })

  it('the_tree_map_colors_neutral_without_a_task', async () => {
    activateModules()
    renderInRouter(<TreesMapOverview />)

    await waitFor(() => expect(lastLayer()?.points).toHaveLength(2))
    expect(lastLayer().id).toBe('gec-tree-points')
    expect(lastLayer().minZoom).toBe(17)
    expect(lastLayer().coloring).toBe(neutralColoring)
    expect(
      lastLayer().points.every(({ properties }) => !('choreStatus' in (properties ?? {}))),
    ).toBe(true)
    expect(screen.queryByText(/chore-layer/)).not.toBeInTheDocument()
  })

  it('loads no trees below the zoom that shows them one by one', async () => {
    activateModules()
    zoom.current = 15
    renderInRouter(<TreesMapOverview />)

    await waitFor(() => expect(lastLayer()).toBeDefined())
    expect(lastLayer().points).toEqual([])
    expect(markerRequests).toEqual([])
  })

  it('colors the trees by the state of an active task and draws its layer below', async () => {
    activateModules('chore')
    server.use(
      http.get(`${API_BASE}/v1/chore/items/states`, () =>
        HttpResponse.json({ [TREE_FIRST_ID]: { status: 'late' } }),
      ),
    )
    renderInRouter(<TreesMapOverview />)

    await waitFor(() =>
      expect(
        lastLayer()?.points.find(({ id }) => id === TREE_FIRST_ID)?.properties?.choreStatus,
      ).toBe('late'),
    )
    expect(lastLayer().coloring.property).toBe('choreStatus')
    expect(
      lastLayer().points.find(({ id }) => id === TREE_SECOND_ID)?.properties?.choreStatus,
    ).toBe('unknown')
    expect(await screen.findByText(/chore-layer:.*:before-gec-tree-points/)).toBeInTheDocument()
  })

  it('forwards the map filters of an active task to the markers request', async () => {
    activateModules('chore')
    mapSearch.current = { 'chore.status': ['late'] }
    renderInRouter(<TreesMapOverview />)

    await waitFor(() =>
      expect(markerRequests.some((params) => params.getAll('chore.status').join() === 'late')).toBe(
        true,
      ),
    )
  })
})
