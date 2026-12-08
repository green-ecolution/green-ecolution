/* eslint-disable @typescript-eslint/ban-ts-comment */
// @ts-nocheck - ad-hoc routes are not part of the generated route tree
import { describe, it, expect, vi, beforeEach } from 'vitest'
import { render, screen, waitFor } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import {
  createRootRoute,
  createRoute,
  createRouter,
  createMemoryHistory,
  RouterProvider,
  Outlet,
} from '@tanstack/react-router'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { UNRESTRICTED, type Permissions } from '@green-ecolution/module-kit/lib/auth/permissions'
import { activateModules, answerChoreStates } from '../../testing/probeTask'

const permissions = vi.fn((): Permissions => new Set<string>())

vi.mock('@green-ecolution/module-kit/lib/auth/usePermissions', () => ({
  usePermissions: () => permissions(),
}))

const getMe = vi.fn()
const listOrganizations = vi.fn()
vi.mock('@green-ecolution/module-kit/api/backendApi', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@green-ecolution/module-kit/api/backendApi')>()),
  userApi: { getMe: () => getMe() as unknown, listMyOrganizations: () => [] },
  organizationApi: { listOrganizations: () => listOrganizations() as unknown },
}))

vi.mock('@green-ecolution/module-kit/lib/auth/authSessionContext', () => ({
  useAuthSession: () => ({ isAuthenticated: true, accessToken: null }),
}))

vi.stubEnv('VITE_AUTH_BYPASS', 'true')

vi.mock('@green-ecolution/module-kit/modules/registry', async () => {
  const { probeTreeTask } = await import('../../testing/probeTask')
  return {
    sortManifests: (manifests: unknown[]) => manifests,
    moduleManifests: [probeTreeTask()],
  }
})

// MapLibre needs a WebGL context, which jsdom does not provide.
vi.mock('@green-ecolution/module-kit/components/map-gl/MapPreview', () => ({
  default: () => <div data-testid="map-preview" />,
}))

const { default: TreeDashboard } = await import('./TreeDashboard')
const { treeApi } = await import('../../api/client')

const tree = {
  id: '11111111-1111-1111-1111-111111111111',
  number: '42',
  species: 'Eiche',
  plantingYear: 2019,
  latitude: 54.7,
  longitude: 9.4,
  provider: null,
  description: '',
  organizationId: 'root',
  sensor: null,
  updatedAt: '2026-01-02T10:00:00Z',
} as unknown as import('../../api/client').Tree

const renderDashboard = (props = { tree }) => {
  const rootRoute = createRootRoute({ component: () => <Outlet /> })
  const indexRoute = createRoute({
    getParentRoute: () => rootRoute,
    path: '/',
    component: () => <TreeDashboard {...props} />,
  })
  const router = createRouter({
    routeTree: rootRoute.addChildren([indexRoute]),
    history: createMemoryHistory({ initialEntries: ['/'] }),
  })
  const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } })
  return render(
    <QueryClientProvider client={queryClient}>
      <RouterProvider router={router} />
    </QueryClientProvider>,
  )
}

describe('TreeDashboard edit link', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    activateModules()
    permissions.mockReturnValue(new Set<string>())
  })

  it('hides the edit link without tree:update', async () => {
    permissions.mockReturnValue(new Set(['tree:read']))
    renderDashboard()
    await screen.findByText('Baum: 42')
    expect(screen.queryByText('Baum bearbeiten')).not.toBeInTheDocument()
  })

  it('links the edit on the map with tree:update', async () => {
    permissions.mockReturnValue(new Set(['tree:update']))
    renderDashboard()
    expect(await screen.findByRole('link', { name: 'Baum bearbeiten' })).toHaveAttribute(
      'href',
      `/map/trees/edit/${tree.id}`,
    )
  })

  it('shows the edit link for unrestricted access', async () => {
    permissions.mockReturnValue(UNRESTRICTED)
    renderDashboard()
    expect(await screen.findByText('Baum bearbeiten')).toBeInTheDocument()
  })
})

describe('TreeDashboard content', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    activateModules()
    permissions.mockReturnValue(UNRESTRICTED)
  })

  it('says so when no sensor is linked', async () => {
    renderDashboard()
    await screen.findByText('Baum: 42')
    expect(screen.getByText('Dieser Baum ist mit keinem Sensor ausgestattet.')).toBeInTheDocument()
  })

  it('links the sensor when one is attached', async () => {
    const withSensor = {
      ...tree,
      sensor: { id: 'EUI-1', status: 'online', model: { id: 'model-1' }, latestData: null },
    } as unknown as import('../../api/client').Tree
    renderDashboard({ tree: withSensor })
    expect(await screen.findByText('EUI-1')).toBeInTheDocument()
    expect(screen.getByText('Online')).toBeInTheDocument()
  })

  it('shows master data only, no watering state or cluster without a task', async () => {
    const stateRequests = answerChoreStates(() => ({}))
    renderDashboard()
    await screen.findByText('Baum: 42')

    expect(screen.getByText('Stammdaten')).toBeInTheDocument()
    expect(screen.queryByText(/Bewässerung/)).not.toBeInTheDocument()
    expect(screen.queryByText(/chore:/)).not.toBeInTheDocument()
    expect(stateRequests).toEqual([])
  })

  it('shows the badge and the detail section of an active task', async () => {
    activateModules('chore')
    answerChoreStates((ids) => Object.fromEntries(ids.map((id) => [id, { status: 'late' }])))
    renderDashboard()

    expect(await screen.findAllByText('chore:late')).toHaveLength(2)
  })
})

describe('TreeDashboard transfer', () => {
  const orgs = [
    { id: 'root', name: 'Green Ecolution', parentId: null, memberCount: 0 },
    { id: 'tbz', name: 'Betriebshof', parentId: 'root', memberCount: 0 },
  ]

  beforeEach(() => {
    vi.clearAllMocks()
    activateModules()
    permissions.mockReturnValue(new Set(['tree:update', 'organization:read']))
    listOrganizations.mockResolvedValue(orgs)
    getMe.mockResolvedValue({
      id: 'me',
      organization: orgs[0],
      roles: [{ id: 'r', name: 'Rolle', organizationId: 'root', permissions: ['tree:update'] }],
    })
  })

  it('moves a tree to the chosen organization without a block of its own', async () => {
    const user = userEvent.setup()
    const transfer = vi.spyOn(treeApi, 'transferTree').mockResolvedValue(undefined)
    renderDashboard({ tree: { ...tree, organizationId: 'tbz' } })

    await user.click(await screen.findByLabelText('Weitere Aktionen'))
    const item = await screen.findByRole('menuitem', { name: 'In andere Organisation verschieben' })
    expect(item).not.toHaveAttribute('aria-disabled', 'true')
    await user.click(item)
    await user.click(screen.getByRole('combobox', { name: /zielorganisation/i }))
    await user.click(screen.getByRole('option', { name: 'Green Ecolution' }))
    await user.click(screen.getByRole('button', { name: 'Verschieben' }))

    await waitFor(() =>
      expect(transfer).toHaveBeenCalledWith({
        treeId: tree.id,
        transferRequest: { organizationId: 'root' },
      }),
    )
  })
})
