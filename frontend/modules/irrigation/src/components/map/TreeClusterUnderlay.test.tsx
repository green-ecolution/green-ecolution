import { beforeEach, describe, expect, it, vi } from 'vitest'
import { Suspense } from 'react'
import { render, screen } from '@testing-library/react'
import type { Map as MaplibreMap } from 'maplibre-gl'
import {
  createMemoryHistory,
  createRootRoute,
  createRouter,
  RouterProvider,
} from '@tanstack/react-router'
import { QueryClient, QueryClientProvider, useSuspenseQuery } from '@tanstack/react-query'
import { MapContext } from '@green-ecolution/module-kit/components/map-gl/MapContext'
import { LAYERS } from '../../lib/mapStyle'
import type { Permissions } from '@green-ecolution/module-kit/lib/auth/permissions'

const permissions = vi.fn((): Permissions => new Set(['tree_cluster:read']))

vi.mock('@green-ecolution/module-kit/lib/auth/usePermissions', () => ({
  usePermissions: () => permissions(),
}))

vi.mock('../../api/queries', async () => {
  const actual = await vi.importActual<typeof import('../../api/queries')>('../../api/queries')
  return {
    ...actual,
    clusterQueries: {
      ...actual.clusterQueries,
      boundaries: () => ({
        queryKey: ['tree-cluster-underlay-test'],
        queryFn: () =>
          Promise.resolve({
            data: [
              {
                id: 'c1',
                name: 'Hafenspitze',
                wateringStatus: 'bad',
                boundary: { type: 'Polygon', coordinates: [] },
              },
            ],
          }),
      }),
    },
  }
})

const { default: TreeClusterUnderlay } = await import('./TreeClusterUnderlay')
const { clusterQueries } = await import('../../api/queries')

const TREE_LAYER = 'tree-detail-marker'

const fakeMap = () => {
  const layers = new Map<string, unknown>([[TREE_LAYER, { id: TREE_LAYER }]])
  const sources = new Map<string, unknown>()
  const addLayer = vi.fn((spec: { id: string }) => layers.set(spec.id, spec))
  const map = {
    style: {} as unknown,
    getSource: (id: string) =>
      sources.has(id) ? { setData: vi.fn(() => Promise.resolve()) } : undefined,
    addSource: (id: string, spec: unknown) => sources.set(id, spec),
    removeSource: (id: string) => sources.delete(id),
    getLayer: (id: string) => layers.get(id),
    addLayer,
    removeLayer: (id: string) => layers.delete(id),
    setPaintProperty: vi.fn(),
    on: vi.fn(),
    off: vi.fn(),
    getCanvas: () => ({ style: { cursor: '' } }),
  }
  return { map, addLayer }
}

// Loads what the underlay loads, so a test can wait until the underlay would have drawn.
const BoundariesLoaded = () => {
  useSuspenseQuery(clusterQueries.boundaries())
  return <span>boundaries loaded</span>
}

const renderUnderlay = (path: string) => {
  const fake = fakeMap()
  const rootRoute = createRootRoute({
    component: () => (
      <MapContext value={fake.map as unknown as MaplibreMap}>
        <span>map</span>
        <Suspense fallback={null}>
          <TreeClusterUnderlay beforeId={TREE_LAYER} ids={['t1']} />
          <BoundariesLoaded />
        </Suspense>
      </MapContext>
    ),
  })
  const router = createRouter({
    routeTree: rootRoute,
    history: createMemoryHistory({ initialEntries: [path] }),
  })
  render(
    <QueryClientProvider client={new QueryClient()}>
      <RouterProvider router={router} />
    </QueryClientProvider>,
  )
  return fake
}

describe('TreeClusterUnderlay', () => {
  beforeEach(() => permissions.mockReturnValue(new Set(['tree_cluster:read'])))

  it('boundaries_lie_under_the_tree_detail_map', async () => {
    const fake = renderUnderlay('/trees/t1')
    await screen.findByText('map')

    await vi.waitFor(() =>
      expect(fake.addLayer).toHaveBeenCalledWith(
        expect.objectContaining({ id: LAYERS.boundaryFill }),
        TREE_LAYER,
      ),
    )
    expect(fake.addLayer).toHaveBeenCalledWith(
      expect.objectContaining({ id: LAYERS.boundaryLine }),
      TREE_LAYER,
    )
  })

  it('leaves the map overview to the clickable boundaries of the irrigation map', async () => {
    const fake = renderUnderlay('/map')
    await screen.findByText('boundaries loaded')

    expect(fake.addLayer).not.toHaveBeenCalled()
  })

  it('leaves the tree map alone for who may not read the groups', async () => {
    permissions.mockReturnValue(new Set(['tree:read']))
    const fake = renderUnderlay('/trees/t1')
    await screen.findByText('boundaries loaded')

    expect(fake.addLayer).not.toHaveBeenCalled()
  })
})
