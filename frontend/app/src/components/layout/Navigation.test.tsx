/* eslint-disable @typescript-eslint/ban-ts-comment */
// @ts-nocheck - ad-hoc routes are not part of the generated route tree
import { describe, it, expect, vi, beforeEach } from 'vitest'
import { render, screen, waitFor } from '@testing-library/react'
import { http, HttpResponse } from 'msw'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { server } from '@green-ecolution/module-kit/testing/mocks/server'
import {
  createRootRoute,
  createRoute,
  createRouter,
  createMemoryHistory,
  RouterProvider,
  Outlet,
} from '@tanstack/react-router'
import { UNRESTRICTED, type Permissions } from '@green-ecolution/module-kit/lib/auth/permissions'

const permissions = vi.fn((): Permissions => new Set<string>())

vi.mock('@green-ecolution/module-kit/lib/auth/usePermissions', () => ({
  usePermissions: () => permissions(),
}))

vi.mock('@green-ecolution/module-kit/lib/auth/authSessionContext', () => ({
  useAuthSession: () => ({ isAuthenticated: true, accessToken: null }),
}))

// The real session needs OIDC settings the test environment does not have.
vi.mock('@green-ecolution/module-kit/lib/auth/session', () => ({
  getAuthSession: () => ({ getAccessToken: () => Promise.resolve(null) }),
}))

// The avatar hook would fire an unmocked /users/me request, which MSW rejects.
vi.mock('@green-ecolution/module-kit/lib/auth/useCurrentUserAvatar', () => ({
  useCurrentUserAvatar: () => undefined,
}))

const adminMode = vi.hoisted(() => ({ value: false }))
vi.mock('@/lib/auth/scope/adminMode', () => ({
  useAdminMode: () => adminMode.value,
}))

const homeOrganizationId = vi.hoisted(() => ({ value: null as string | null | undefined }))
vi.mock('@/lib/auth/scope/settingsOrganization', () => ({
  useSettingsHomeOrganizationId: () => homeOrganizationId.value,
}))

// `green` stands for a module with green-space pages, a map and plans, `boxes`
// for one with an asset page and a map, `probe` for one with a single link.
vi.mock('@green-ecolution/module-kit/modules/registry', async () => {
  const { probeKey, probeModule, probePermission } =
    await import('@green-ecolution/module-kit/testing/probeManifest')
  const { probePlanning } = await import('@green-ecolution/module-kit/testing/planningManifest')
  const { z } = await import('zod')
  const link = (key: string, to: string, section: string) => ({
    key: `nav-${key}`,
    to,
    labelKey: probeKey(`nav.${key}`),
    icon: () => null,
    section,
  })
  const map = (permissions: string[], navSection?: string) => ({
    permissions,
    navSection,
    searchSchema: z.object({}),
    interactiveLayerIds: [],
    Overview: () => null,
  })
  const thingRead = probePermission('thing', 'read')
  const groupRead = probePermission('group', 'read')
  const boxRead = probePermission('box', 'read')
  return {
    moduleManifests: [
      probeModule('green', {
        nav: {
          links: [
            link('groups', '/groups', 'greenspaces'),
            link('things', '/things', 'greenspaces'),
            link('report', '/report', 'analysis'),
          ],
        },
        routePermissions: {
          '/things': [thingRead],
          '/groups': [groupRead],
          '/report': [thingRead, groupRead, 'vehicle:read', 'sensor:read'],
        },
        map: map([thingRead, groupRead], 'greenspaces'),
        planning: probePlanning(),
      }),
      probeModule('boxes', {
        nav: { links: [link('boxes', '/boxes', 'assets')] },
        routePermissions: { '/boxes': [boxRead] },
        map: map([boxRead]),
      }),
      probeModule('probe', {
        nav: {
          links: [
            {
              key: 'nav-probe',
              to: '/probe',
              labelKey: probeKey('label'),
              icon: () => null,
              section: 'planning',
            },
          ],
        },
      }),
    ],
  }
})

const { default: Navigation } = await import('./Navigation')

const respondWithActive = (active: string[]) =>
  server.use(
    http.get('*/v1/modules', () =>
      HttpResponse.json({
        modules: [
          { key: 'green', kind: 'task' },
          { key: 'boxes', kind: 'task' },
          { key: 'probe', kind: 'task' },
        ],
        organizations: [{ organizationId: 'a', active }],
      }),
    ),
  )

const respondWithServices = (pluginsEnabled: boolean) =>
  server.use(
    http.get('*/v1/info/services', () =>
      HttpResponse.json({
        items: [
          {
            name: 'plugins',
            enabled: pluginsEnabled,
            healthy: true,
            lastChecked: '2026-10-28T00:00:00Z',
            message: '',
            responseTimeMs: 0,
          },
        ],
      }),
    ),
  )

const settledPluginViews = (queryClient: QueryClient) =>
  waitFor(() => {
    const state = queryClient.getQueryState(['plugins', 'views'])
    expect(state?.status === 'success' || state?.status === 'error').toBe(true)
  })

const renderNavigation = () => {
  const rootRoute = createRootRoute({ component: () => <Outlet /> })
  const indexRoute = createRoute({
    getParentRoute: () => rootRoute,
    path: '/',
    component: () => <Navigation isOpen closeSidebar={() => undefined} />,
  })
  const pluginRoute = createRoute({
    getParentRoute: () => rootRoute,
    path: '/plugin/$slug',
    component: () => null,
  })
  const router = createRouter({
    routeTree: rootRoute.addChildren([indexRoute, pluginRoute]),
    history: createMemoryHistory({ initialEntries: ['/'] }),
  })

  const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } })
  const result = render(
    <QueryClientProvider client={queryClient}>
      <RouterProvider router={router} />
    </QueryClientProvider>,
  )
  return { ...result, queryClient }
}

describe('Navigation', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    adminMode.value = false
    homeOrganizationId.value = 'org-root'
    respondWithActive(['green'])
  })

  it('shows only the entries the permissions allow', async () => {
    permissions.mockReturnValue(new Set(['thing:read']))

    renderNavigation()

    await waitFor(() => {
      expect(screen.getByText('Dinge')).toBeInTheDocument()
    })
    // thing:read satisfies the map (thing OR group) and the report (any read).
    expect(screen.getByText('Karte')).toBeInTheDocument()
    expect(screen.getByText('Bericht')).toBeInTheDocument()
    expect(screen.queryByText('Dinggruppen')).not.toBeInTheDocument()
    expect(screen.queryByText('Einsatzpläne')).not.toBeInTheDocument()
    expect(screen.queryByText('Fahrzeuge')).not.toBeInTheDocument()
    expect(screen.queryByText('Sensoren')).not.toBeInTheDocument()
  })

  it('drops the headline of a section without any reachable entry', async () => {
    permissions.mockReturnValue(new Set(['thing:read']))

    renderNavigation()

    await waitFor(() => {
      expect(screen.getByText('Grünflächen')).toBeInTheDocument()
    })
    expect(screen.queryByText('Planung')).not.toBeInTheDocument()
  })

  it('shows every entry for unrestricted access', async () => {
    permissions.mockReturnValue(UNRESTRICTED)

    renderNavigation()

    await waitFor(() => {
      expect(screen.getByText('Dinggruppen')).toBeInTheDocument()
    })
    expect(screen.getByText('Fahrzeuge')).toBeInTheDocument()
    expect(screen.getByText('Sensoren')).toBeInTheDocument()
    expect(screen.getByText('Einsatzpläne')).toBeInTheDocument()
    // Mitarbeitende lives under settings now, not the global nav.
    expect(screen.queryByText('Mitarbeitende')).not.toBeInTheDocument()
  })

  it('lists the link of a module only while the module is active', async () => {
    permissions.mockReturnValue(UNRESTRICTED)
    respondWithActive(['probe'])
    renderNavigation()

    expect(await screen.findByText('Probe')).toBeInTheDocument()
  })

  it('omits the link of a module that is not active', async () => {
    permissions.mockReturnValue(UNRESTRICTED)
    respondWithActive(['green'])
    renderNavigation()

    await screen.findByText('Dinge')
    expect(screen.queryByText('Probe')).not.toBeInTheDocument()
  })

  it('shows neither map, module pages nor plans without an active module', async () => {
    permissions.mockReturnValue(UNRESTRICTED)
    respondWithActive([])
    const { queryClient } = renderNavigation()

    await screen.findByText('Fahrzeuge')
    await waitFor(() => expect(queryClient.getQueryState(['modules'])?.status).toBe('success'))
    expect(screen.queryByText('Karte')).not.toBeInTheDocument()
    expect(screen.getByText('Sensoren')).toBeInTheDocument()
    expect(screen.queryByText('Dinge')).not.toBeInTheDocument()
    expect(screen.queryByText('Dinggruppen')).not.toBeInTheDocument()
    expect(screen.queryByText('Bericht')).not.toBeInTheDocument()
    expect(screen.queryByText('Einsatzpläne')).not.toBeInTheDocument()
  })

  it('renders the core sections without module links while the modules request is pending', async () => {
    permissions.mockReturnValue(UNRESTRICTED)
    server.use(http.get('*/v1/modules', () => new Promise<never>(() => undefined)))
    renderNavigation()

    expect(await screen.findByText('Fahrzeuge')).toBeInTheDocument()
    expect(screen.queryByText('Karte')).not.toBeInTheDocument()
    expect(screen.queryByText('Dinge')).not.toBeInTheDocument()
    expect(screen.queryByText('Einsatzpläne')).not.toBeInTheDocument()
  })

  it('renders the core sections when the modules request fails', async () => {
    permissions.mockReturnValue(UNRESTRICTED)
    server.use(http.get('*/v1/modules', () => HttpResponse.json({ error: 'x' }, { status: 500 })))
    const { queryClient } = renderNavigation()

    expect(await screen.findByText('Fahrzeuge')).toBeInTheDocument()
    await waitFor(() => expect(queryClient.getQueryState(['modules'])?.status).toBe('error'))
    expect(screen.getByText('Sensoren')).toBeInTheDocument()
    expect(screen.queryByText('Dinge')).not.toBeInTheDocument()
  })

  it('keeps the module links in their manifest order inside the sections', async () => {
    permissions.mockReturnValue(UNRESTRICTED)
    renderNavigation()

    await screen.findByText('Dinge')
    const labels = screen.getAllByRole('link').map((link) => link.textContent)
    const position = (label: string) => labels.indexOf(label)
    expect(position('Karte')).toBeLessThan(position('Dinggruppen'))
    expect(position('Dinggruppen')).toBeLessThan(position('Dinge'))
    expect(position('Dinge')).toBeLessThan(position('Einsatzpläne'))
    expect(position('Sensoren')).toBeLessThan(position('Bericht'))
  })

  describe('map link', () => {
    const sidebarTexts = (container: HTMLElement) =>
      [...container.querySelectorAll('p, a')].map((element) => element.textContent)

    it('puts the map link into the section the first map module names', async () => {
      permissions.mockReturnValue(UNRESTRICTED)
      respondWithActive(['green', 'boxes'])
      const { container } = renderNavigation()

      await screen.findByText('Kisten')
      const texts = sidebarTexts(container)
      expect(texts.indexOf('Grünflächen')).toBeLessThan(texts.indexOf('Karte'))
      expect(texts.indexOf('Karte')).toBeLessThan(texts.indexOf('Bestand'))
      expect(screen.getAllByText('Karte')).toHaveLength(1)
    })

    it('puts the map link under assets when the module names no section', async () => {
      permissions.mockReturnValue(UNRESTRICTED)
      respondWithActive(['boxes'])
      const { container } = renderNavigation()

      await screen.findByText('Kisten')
      const texts = sidebarTexts(container)
      expect(texts).not.toContain('Grünflächen')
      expect(texts.indexOf('Bestand')).toBeLessThan(texts.indexOf('Karte'))
      expect(texts.indexOf('Karte')).toBeLessThan(texts.indexOf('Kisten'))
    })

    it('shows no map link without a module that draws on the map', async () => {
      permissions.mockReturnValue(UNRESTRICTED)
      respondWithActive(['probe'])
      renderNavigation()

      await screen.findByText('Probe')
      expect(screen.queryByText('Karte')).not.toBeInTheDocument()
    })
  })

  describe('assets section', () => {
    it('lists the link of an asset module under the assets headline while it is active', async () => {
      permissions.mockReturnValue(new Set(['box:read']))
      respondWithActive(['boxes'])
      renderNavigation()

      expect(await screen.findByText('Bestand')).toBeInTheDocument()
      expect(screen.getByText('Kisten')).toBeInTheDocument()
    })

    it('keeps only the sensors under the assets headline while the asset module is not active', async () => {
      permissions.mockReturnValue(UNRESTRICTED)
      respondWithActive(['green'])
      renderNavigation()

      await screen.findByText('Dinge')
      expect(screen.getByText('Bestand')).toBeInTheDocument()
      expect(screen.getByText('Sensoren')).toBeInTheDocument()
      expect(screen.queryByText('Kisten')).not.toBeInTheDocument()
    })

    it('omits the section without the right to read the asset', async () => {
      permissions.mockReturnValue(new Set(['thing:read']))
      respondWithActive(['green', 'boxes'])
      renderNavigation()

      await screen.findByText('Dinge')
      expect(screen.queryByText('Bestand')).not.toBeInTheDocument()
      expect(screen.queryByText('Kisten')).not.toBeInTheDocument()
    })
  })

  it('keeps the always-open settings entry for a user without any grant', async () => {
    permissions.mockReturnValue(new Set<string>())

    renderNavigation()

    await waitFor(() => {
      expect(screen.getByText('Einstellungen')).toBeInTheDocument()
    })
    expect(screen.queryByText('Grünflächen')).not.toBeInTheDocument()
    expect(screen.queryByText('Dinge')).not.toBeInTheDocument()
  })

  it('lists the plugin views the user may open', async () => {
    permissions.mockReturnValue(UNRESTRICTED)
    server.use(
      http.get('/api-local/v1/plugins/views', () =>
        HttpResponse.json([{ slug: 'sensor-setup', name: 'Sensor-Einrichtung' }]),
      ),
    )
    renderNavigation()

    expect(await screen.findByText('Plugins')).toBeVisible()
    expect(screen.getByRole('link', { name: 'Sensor-Einrichtung' })).toHaveAttribute(
      'href',
      '/plugin/sensor-setup',
    )
  })

  it('shows no plugin section when no view is openable', async () => {
    permissions.mockReturnValue(UNRESTRICTED)
    const { queryClient } = renderNavigation()

    await screen.findByText('Sensoren')
    await settledPluginViews(queryClient)
    expect(screen.queryByText('Plugins')).not.toBeInTheDocument()
  })

  it('shows no plugin section when the plugin feature is off', async () => {
    permissions.mockReturnValue(UNRESTRICTED)
    server.use(
      http.get('/api-local/v1/plugins/views', () =>
        HttpResponse.json({ error: 'disabled', code: 'feature.plugins_disabled' }, { status: 503 }),
      ),
    )
    const { queryClient } = renderNavigation()

    await screen.findByText('Sensoren')
    await settledPluginViews(queryClient)
    expect(screen.queryByText('Plugins')).not.toBeInTheDocument()
  })

  it('shows the instance entries and no operational ones in admin mode', async () => {
    permissions.mockReturnValue(UNRESTRICTED)
    adminMode.value = true
    respondWithServices(true)

    renderNavigation()

    expect(await screen.findByText('Mandanten')).toBeInTheDocument()
    expect(screen.getByText('Instanz')).toBeInTheDocument()
    expect(screen.getByText('Organisation').closest('a')).toHaveAttribute(
      'href',
      '/settings/organization/org-root',
    )
    expect(screen.getByText('Team & Rollen').closest('a')).toHaveAttribute(
      'href',
      '/settings/organization/org-root/members',
    )
    expect(await screen.findByText('Plugins')).toBeInTheDocument()
    expect(screen.getByText('Plugins').closest('a')).toHaveAttribute(
      'href',
      '/settings/organization/org-root/plugins',
    )
    expect(screen.getByText('Systeminformationen')).toBeInTheDocument()
    expect(screen.getByText('Handbuch')).toBeInTheDocument()
    expect(screen.queryByText('Karte')).not.toBeInTheDocument()
    expect(screen.queryByText('Fahrzeuge')).not.toBeInTheDocument()
    expect(screen.queryByText('Sensoren')).not.toBeInTheDocument()
    expect(screen.queryByText('Einsatzpläne')).not.toBeInTheDocument()
  })

  it.each([null, undefined])(
    'hides the team and plugin entries while the organization is %s',
    async (unresolved) => {
      permissions.mockReturnValue(UNRESTRICTED)
      adminMode.value = true
      homeOrganizationId.value = unresolved
      respondWithServices(true)

      renderNavigation()

      expect(await screen.findByText('Mandanten')).toBeInTheDocument()
      expect(screen.getByText('Organisation').closest('a')).toHaveAttribute(
        'href',
        '/settings/organization',
      )
      expect(screen.queryByText('Team & Rollen')).not.toBeInTheDocument()
      expect(screen.queryByText('Plugins')).not.toBeInTheDocument()
    },
  )

  it('filters the admin entries by permission and feature', async () => {
    permissions.mockReturnValue(new Set(['organization:read']))
    adminMode.value = true
    respondWithServices(false)

    renderNavigation()

    expect(await screen.findByText('Organisation')).toBeInTheDocument()
    expect(screen.getByText('Mandanten')).toBeInTheDocument()
    expect(screen.queryByText('Team & Rollen')).not.toBeInTheDocument()
    expect(screen.queryByText('Plugins')).not.toBeInTheDocument()
  })
})
