import { beforeEach, describe, expect, it, vi } from 'vitest'
import { render, screen, waitFor } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { http, HttpResponse } from 'msw'
import {
  createMemoryHistory,
  createRootRoute,
  createRoute,
  createRouter,
  RouterProvider,
} from '@tanstack/react-router'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { useContributedMapFilters } from '@green-ecolution/module-kit/components/general/objects/useContributedMapFilters'
import { server } from '@green-ecolution/module-kit/testing/mocks/server'
import { API_BASE } from '@green-ecolution/module-kit/testing/api'
import { treeObject } from '../../lib/targets'

vi.stubEnv('VITE_AUTH_BYPASS', 'true')

vi.mock('@green-ecolution/module-kit/lib/auth/usePermissions', () => ({
  usePermissions: () => new Set(['tree_cluster:create']),
}))

// The core map route owns the search; here a plain route stands in for it.
vi.mock('../../lib/mapSearch', async (importOriginal) => {
  const actual = await importOriginal<typeof import('../../lib/mapSearch')>()
  const { useSearch } = await import('@tanstack/react-router')
  return {
    ...actual,
    useIrrigationMapSearch: () =>
      useSearch({
        strict: false,
        select: (search) => actual.irrigationMapSearchSchema.parse(search),
      }),
  }
})

const { default: MapToolbarBar } = await import('./MapToolbarBar')

const activate = (...keys: string[]) =>
  server.use(
    http.get(`${API_BASE}/v1/modules`, () =>
      HttpResponse.json({
        modules: keys.map((key) => ({ key, kind: key === 'trees' ? 'inventory' : 'task' })),
        organizations: [{ organizationId: 'org-1', active: keys }],
      }),
    ),
  )

// What the trees overview sends along with its markers request.
const TreeLayerFilters = () => (
  <output aria-label="tree layer filters">
    {JSON.stringify(useContributedMapFilters(treeObject))}
  </output>
)

const renderMap = () => {
  const rootRoute = createRootRoute()
  const mapRoute = createRoute({
    getParentRoute: () => rootRoute,
    path: '/map',
    component: () => (
      <>
        <MapToolbarBar />
        <TreeLayerFilters />
      </>
    ),
  })
  const router = createRouter({
    routeTree: rootRoute.addChildren([mapRoute]),
    history: createMemoryHistory({ initialEntries: ['/map'] }),
  })
  render(
    <QueryClientProvider
      client={new QueryClient({ defaultOptions: { queries: { retry: false } } })}
    >
      <RouterProvider router={router} />
    </QueryClientProvider>,
  )
  return router
}

describe('MapToolbarBar', () => {
  beforeEach(() => activate('trees', 'irrigation'))

  it('the_status_toggle_filters_the_tree_layer', async () => {
    const router = renderMap()

    await userEvent.click(await screen.findByRole('button', { name: 'Filter und Aktionen' }))
    await userEvent.click(screen.getByRole('button', { name: 'Sehr trocken' }))

    await waitFor(() =>
      expect(router.state.location.search).toMatchObject({ 'irrigation.watering_status': ['bad'] }),
    )
    await waitFor(() =>
      expect(screen.getByRole('status', { name: 'tree layer filters' })).toHaveTextContent(
        JSON.stringify({ 'irrigation.watering_status': ['bad'] }),
      ),
    )
  })

  it('a second toggle of the status lifts the filter again', async () => {
    const router = renderMap()

    await userEvent.click(await screen.findByRole('button', { name: 'Filter und Aktionen' }))
    await userEvent.click(screen.getByRole('button', { name: 'Sehr trocken' }))
    await userEvent.click(screen.getByRole('button', { name: 'Sehr trocken' }))

    await waitFor(() =>
      expect(router.state.location.search).not.toHaveProperty(['irrigation.watering_status']),
    )
  })
})
