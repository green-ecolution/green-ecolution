import { Suspense, use, useEffect, type ReactNode, type RefObject } from 'react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { act, render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { http, HttpResponse } from 'msw'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { toast, Toaster } from '@green-ecolution/ui'
import { server } from '@green-ecolution/module-kit/testing/mocks/server'
import {
  probeKey,
  probeModule,
  probeSetupStep,
} from '@green-ecolution/module-kit/testing/probeManifest'
import { probePlanning } from '@green-ecolution/module-kit/testing/planningManifest'
import type { ModuleManifest, ModuleMap } from '@green-ecolution/module-kit/modules/types'
import { DEMO_USER_ID } from '@green-ecolution/module-kit/lib/auth/scope/organizationScopeStore'
import {
  memoryKey,
  readMemory,
  resetMemoryCache,
  writeMemory,
  type SetupMemory,
} from '@/components/dashboard/setup/setupMemory'
import { SetupPointerContext } from '@/components/dashboard/setup/setupPointer'
import type { SetupTownProps } from '@/components/dashboard/setup/town/SetupTown'

const state = vi.hoisted(() => ({
  manifests: [] as ModuleManifest[],
  permissions: new Set<string>(),
  mapThrows: false,
  setupRights: new Set<string>(),
  setupThrows: false,
  townThrows: false,
  /** The town holds back its ready report, as a scene before its first frame. */
  townWaits: false,
  town: undefined as SetupTownProps | undefined,
  pointerInside: null as RefObject<boolean> | null,
}))

vi.mock('@tanstack/react-router', () => ({
  createFileRoute: () => (options: { component: unknown }) => options,
  Link: ({ children, to, ...rest }: { children?: ReactNode; to: string }) => (
    <a href={to} {...rest}>
      {children}
    </a>
  ),
}))

vi.mock('@green-ecolution/module-kit/modules/registry', () => ({
  moduleManifests: state.manifests,
}))

vi.mock('@green-ecolution/module-kit/lib/auth/useCurrentUser', () => ({
  useCurrentUser: () => ({ firstName: 'Jana', lastName: 'Meier' }),
}))

vi.mock('@green-ecolution/module-kit/lib/auth/usePermissions', () => ({
  usePermissions: () => state.permissions,
}))

// MapLibre needs WebGL; the stub throws the way it does in a browser without it.
vi.mock('@green-ecolution/module-kit/components/map-gl/MapPreview', () => ({
  default: ({ children, ariaLabel }: { children?: ReactNode; ariaLabel?: string }) => {
    if (state.mapThrows) throw new Error('WebGL not supported')
    return (
      <div role="img" aria-label={ariaLabel}>
        {children}
      </div>
    )
  },
}))

vi.mock('@/lib/auth/usePermissionsIn', () => ({
  usePermissionsIn: () => {
    if (state.setupThrows) throw new Error('permissions broke')
    return state.setupRights
  },
}))

vi.mock('@/components/dashboard/setup/town/SetupTown', () => ({
  default: function SetupTownStub(props: SetupTownProps) {
    if (state.townThrows) throw new Error('Error creating WebGL context')
    state.town = props
    state.pointerInside = use(SetupPointerContext)
    const { onReady } = props
    useEffect(() => {
      if (!state.townWaits) onReady?.()
    }, [onReady])
    return (
      <div data-testid="setup-town" data-focus={props.focus ?? ''}>
        {props.hovered ?? 'none'}
        {props.message}
      </div>
    )
  },
}))

const { Route } = await import('./dashboard')
const Dashboard = (Route as unknown as { component: () => React.JSX.Element }).component

const dashboard = {
  figures: {
    thing_bad: {
      labelKey: probeKey('statistics.thing.label'),
      link: { to: '/things' },
    },
  },
  attention: {
    thing_dry: {
      icon: () => null,
      kindLabelKey: probeKey('target.label'),
      reasonKey: probeKey('detail.title'),
      link: (id: string) => ({ to: `/things/${id}` }),
    },
  },
}

const withMap = (manifest: ModuleManifest, PreviewLayer: () => ReactNode): ModuleManifest => ({
  ...manifest,
  map: { permissions: [], PreviewLayer } as unknown as ModuleMap,
})

const setManifests = (...manifests: ModuleManifest[]) =>
  state.manifests.splice(0, state.manifests.length, ...manifests)

const attentionRow = (module: string, label: string, id: string) => ({
  label,
  module,
  organization_id: 'org-1',
  reason_code: 'thing_dry',
  reason_values: { number: 7 },
  severity: 'critical',
  target: { module, kind: 'thing', id },
  weight: 0.8,
})

const sensorOffline = {
  figure: { module: null, kind: 'sensor_offline', count: 2, severity: 'warning' },
  row: {
    label: 'Sensor 3',
    module: null,
    organization_id: 'org-1',
    reason_code: 'sensor_offline',
    reason_values: { hours: 5 },
    sensor_id: 'eui-3',
    severity: 'warning',
    target: null,
    weight: 0.2,
  },
}

const respondWithDashboard = (body: () => Response) => server.use(http.get('*/v1/dashboard', body))

const activePlan = {
  id: 'plan-1',
  module: 'alpha',
  status: 'active',
  date: '2026-12-04',
  description: 'Kurpark und Friedhof',
  stops: ['stop-1'],
  total_demand: 0,
  distance: 0,
  transporter: { number_plate: 'SE-GE 12' },
  user_ids: [],
  cancellation_note: '',
  transporter_capacity_used: true,
  created_at: '2026-12-01T08:00:00Z',
  updated_at: '2026-12-01T08:00:00Z',
}

const respondWithPlans = (body: () => Response) => server.use(http.get('*/v1/plans', body))

const plansOf = (plans: unknown[]) => () =>
  HttpResponse.json({
    data: plans,
    pagination: { current_page: 1, total_pages: 1, total_records: plans.length },
  })

const activate = (...keys: string[]) =>
  server.use(
    http.get('*/v1/modules', () =>
      HttpResponse.json({
        modules: [
          { key: 'alpha', kind: 'task' },
          { key: 'beta', kind: 'task' },
          { key: 'gamma', kind: 'task' },
        ],
        organizations: [{ organization_id: 'org-1', active: keys }],
      }),
    ),
  )

const renderDashboard = (
  queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } }),
) =>
  render(
    <QueryClientProvider client={queryClient}>
      <Suspense fallback={null}>
        <Dashboard />
      </Suspense>
      <Toaster />
    </QueryClientProvider>,
  )

describe('/dashboard', () => {
  beforeEach(() => {
    // The generated client asks the auth session for a token; the demo session needs no OIDC settings.
    vi.stubEnv('VITE_AUTH_BYPASS', 'true')
    setManifests(probeModule('alpha', { dashboard }), probeModule('beta', { dashboard }))
    state.permissions = new Set(['thing:read'])
    state.mapThrows = false
    state.setupRights = new Set()
    state.setupThrows = false
    state.townThrows = false
    state.townWaits = false
    state.town = undefined
    state.pointerInside = null
    activate('alpha')
    server.use(
      http.get('*/v1/users/me/plans', () => HttpResponse.json([])),
      http.get('*/v1/users/me/organizations', () =>
        HttpResponse.json([{ id: 'org-1', name: 'Betriebshof', parent_id: null }]),
      ),
      http.get('*/v1/users/me/map-view', () => HttpResponse.json({ center: [54.79, 9.43] })),
    )
    respondWithDashboard(() =>
      HttpResponse.json({
        figures: [
          { module: 'alpha', kind: 'thing_bad', count: 4, severity: 'critical' },
          { module: 'beta', kind: 'thing_bad', count: 9, severity: 'critical' },
        ],
        attention: [
          attentionRow('alpha', 'Ding A', 'a-1'),
          attentionRow('beta', 'Gruppe Nord', 'b-1'),
        ],
        totals: [],
      }),
    )
  })

  afterEach(() => {
    // Sonner replays still active toasts into the next test's Toaster.
    toast.dismiss()
    localStorage.clear()
    resetMemoryCache()
    vi.useRealTimers()
    vi.unstubAllEnvs()
    vi.restoreAllMocks()
  })

  it('shows what the endpoint sends for active modules and nothing of an inactive one', async () => {
    renderDashboard()

    expect(await screen.findByText('Ding A')).toBeInTheDocument()
    expect(screen.getAllByRole('link', { name: /Dinge gesamt/ })).toHaveLength(1)
    expect(screen.queryByText('Gruppe Nord')).not.toBeInTheDocument()
    // The endpoint leaves the sensor parts out for a caller without `sensor:read`.
    expect(screen.queryByText('Sensoren offline')).not.toBeInTheDocument()
  })

  it('shows the core sensor figure and row when the endpoint sends them', async () => {
    respondWithDashboard(() =>
      HttpResponse.json({
        figures: [sensorOffline.figure],
        attention: [sensorOffline.row],
        totals: [],
      }),
    )
    renderDashboard()

    expect(
      await screen.findByRole('link', { name: 'Sensoren offline: 2, Liste öffnen' }),
    ).toBeInTheDocument()
    expect(screen.getByText('Seit 5 Stunden ohne Messwert')).toBeInTheDocument()
    expect(screen.getByText('Sensor 3').closest('a')).toHaveAttribute('href', '/sensors/$sensorId')
  })

  it('keeps the page when the dashboard endpoint fails', async () => {
    respondWithDashboard(() => HttpResponse.json({ error: 'kaputt' }, { status: 500 }))
    renderDashboard()

    expect(await screen.findByRole('heading', { level: 1 })).toBeInTheDocument()
    expect(screen.queryByText('Braucht Aufmerksamkeit')).not.toBeInTheDocument()
  })

  it.each([
    [8, 'Guten Morgen, Jana'],
    [13, 'Guten Tag, Jana'],
    [19, 'Guten Abend, Jana'],
  ])('greets at %i:00 with "%s"', async (hour, greeting) => {
    vi.useFakeTimers({ toFake: ['Date'] })
    vi.setSystemTime(new Date(2026, 11, 4, hour, 0))
    renderDashboard()

    expect(await screen.findByRole('heading', { level: 1, name: greeting })).toBeInTheDocument()
    expect(screen.getByText('Freitag, 4. Dezember')).toBeInTheDocument()
  })

  describe('setup checklist', () => {
    const emptyTenant = () =>
      respondWithDashboard(() =>
        HttpResponse.json({
          figures: [],
          attention: [],
          totals: [{ module: null, kind: 'vehicle', count: 0 }],
        }),
      )

    beforeEach(emptyTenant)

    it('shows first for a new tenant when the caller may set up', async () => {
      state.setupRights = new Set(['vehicle:create', 'start_point:create'])
      renderDashboard()

      const checklist = await screen.findByRole('heading', {
        name: 'Richte deinen Betriebshof ein',
      })
      const greeting = screen.getByRole('heading', { level: 1 })
      expect(greeting.compareDocumentPosition(checklist)).toBe(Node.DOCUMENT_POSITION_FOLLOWING)
      expect(screen.getByText('0 von 2 Schritten erledigt')).toBeInTheDocument()
      expect(screen.queryByText('Einrichtung läuft')).not.toBeInTheDocument()
    })

    const sectionHeadings = () =>
      screen.getAllByRole('heading', { level: 2 }).map(({ textContent }) => textContent)
    const withSituationMap = () =>
      setManifests(withMap(probeModule('alpha', { dashboard }), () => null))

    it('shows an empty tenant only the greeting and the setup', async () => {
      withSituationMap()
      state.setupRights = new Set(['vehicle:create'])
      renderDashboard()

      await screen.findByRole('heading', { name: 'Richte deinen Betriebshof ein' })
      expect(screen.getByRole('heading', { level: 1 })).toBeInTheDocument()
      expect(sectionHeadings()).toEqual(['Richte deinen Betriebshof ein'])
    })

    it('keeps the attention list below the setup', async () => {
      state.setupRights = new Set(['vehicle:create'])
      respondWithDashboard(() =>
        HttpResponse.json({
          figures: [],
          attention: [attentionRow('alpha', 'Ding A', 'a-1')],
          totals: [{ module: null, kind: 'vehicle', count: 0 }],
        }),
      )
      renderDashboard()

      const setup = await screen.findByRole('heading', { name: 'Richte deinen Betriebshof ein' })
      const attention = await screen.findByRole('heading', { name: 'Braucht Aufmerksamkeit' })
      expect(setup.compareDocumentPosition(attention)).toBe(Node.DOCUMENT_POSITION_FOLLOWING)
      expect(sectionHeadings()).toEqual(['Richte deinen Betriebshof ein', 'Braucht Aufmerksamkeit'])
    })

    it('shows the situation map below the setup once a module step is done', async () => {
      setManifests(
        withMap(
          probeModule('alpha', {
            dashboard: {
              ...dashboard,
              setupStep: {
                titleKey: probeKey('target.label'),
                textKey: probeKey('detail.title'),
                actionKey: probeKey('detail.title'),
                link: { to: '/things/new' },
                totalKind: 'thing',
                permission: 'thing:create',
              },
            },
          }),
          () => null,
        ),
      )
      state.setupRights = new Set(['vehicle:create'])
      respondWithDashboard(() =>
        HttpResponse.json({
          figures: [],
          attention: [],
          totals: [
            { module: 'alpha', kind: 'thing', count: 3 },
            { module: null, kind: 'vehicle', count: 0 },
          ],
        }),
      )
      renderDashboard()

      await screen.findByRole('heading', { name: 'Richte deinen Betriebshof ein' })
      expect(sectionHeadings()).toEqual(['Richte deinen Betriebshof ein', 'Lagekarte'])
    })

    it('closes the setup with the X and brings it back with "Rückgängig"', async () => {
      state.setupRights = new Set(['vehicle:create'])
      renderDashboard()

      await userEvent.click(await screen.findByRole('button', { name: 'Einrichtung schließen' }))
      expect(
        screen.queryByRole('heading', { name: 'Richte deinen Betriebshof ein' }),
      ).not.toBeInTheDocument()
      expect(await screen.findByText('Einrichtung geschlossen')).toBeInTheDocument()

      await userEvent.click(screen.getByRole('button', { name: 'Rückgängig' }))
      expect(
        await screen.findByRole('heading', { name: 'Richte deinen Betriebshof ein' }),
      ).toBeInTheDocument()
    })

    it('shows the sections and no pending note once the setup is closed', async () => {
      withSituationMap()
      state.setupRights = new Set(['vehicle:create'])
      renderDashboard()

      await userEvent.click(await screen.findByRole('button', { name: 'Einrichtung schließen' }))

      expect(await screen.findByRole('heading', { name: 'Lagekarte' })).toBeInTheDocument()
      expect(sectionHeadings()).toEqual(['Lagekarte'])
      expect(screen.queryByText('Einrichtung läuft')).not.toBeInTheDocument()
    })

    it('refetches the totals on a second visit with the same cache', async () => {
      // The station step stays open, so the checklist still shows once the vehicle is done.
      state.setupRights = new Set(['vehicle:create', 'start_point:create'])
      // The global default of main.tsx
      const queryClient = new QueryClient({
        defaultOptions: { queries: { retry: false, staleTime: 60_000 } },
      })
      respondWithDashboard(() =>
        HttpResponse.json({
          figures: [],
          attention: [],
          totals: [
            { module: null, kind: 'vehicle', count: 0 },
            { module: null, kind: 'station', count: 0 },
          ],
        }),
      )
      const first = renderDashboard(queryClient)
      const vehicleRow = async () =>
        (await screen.findAllByRole('listitem')).find((row) =>
          row.textContent?.includes('Fahrzeug anlegen'),
        )!
      expect(within(await vehicleRow()).queryByText('Erledigt')).not.toBeInTheDocument()
      first.unmount()

      respondWithDashboard(() =>
        HttpResponse.json({
          figures: [],
          attention: [],
          totals: [
            { module: null, kind: 'vehicle', count: 1 },
            { module: null, kind: 'station', count: 0 },
          ],
        }),
      )
      renderDashboard(queryClient)

      await waitFor(async () =>
        expect(within(await vehicleRow()).getByText('Erledigt')).toBeInTheDocument(),
      )
    })

    it('shows the setup town next to the checklist', async () => {
      state.setupRights = new Set(['vehicle:create'])
      renderDashboard()

      expect(await screen.findByTestId('setup-town')).toHaveTextContent('none')
    })

    it('keeps the checklist and shows the scene image when the town fails', async () => {
      vi.spyOn(console, 'error').mockImplementation(() => undefined)
      state.townThrows = true
      state.setupRights = new Set(['vehicle:create'])
      const { container } = renderDashboard()

      expect(
        await screen.findByRole('heading', { name: 'Richte deinen Betriebshof ein' }),
      ).toBeInTheDocument()
      expect(container.querySelector('img[src*="szene-giesswagen"]')).toHaveAttribute('alt', '')
      expect(screen.queryByTestId('setup-town')).not.toBeInTheDocument()
    })

    it('tells a caller without any create right that the setup is running', async () => {
      renderDashboard()

      expect(await screen.findByRole('heading', { name: 'Einrichtung läuft' })).toBeInTheDocument()
      expect(
        screen.queryByRole('heading', { name: 'Richte deinen Betriebshof ein' }),
      ).not.toBeInTheDocument()
    })

    it('does not call a set-up tenant pending for a caller who may not read stations or vehicles', async () => {
      setManifests(
        probeModule('alpha', {
          dashboard: {
            ...dashboard,
            setupStep: {
              titleKey: probeKey('target.label'),
              textKey: probeKey('detail.title'),
              actionKey: probeKey('detail.title'),
              link: { to: '/things/new' },
              totalKind: 'thing',
              permission: 'thing:create',
            },
          },
        }),
      )
      state.setupRights = new Set(['sensor:create'])
      respondWithDashboard(() =>
        HttpResponse.json({
          figures: [{ module: 'alpha', kind: 'thing_bad', count: 0, severity: null }],
          attention: [],
          totals: [
            { module: 'alpha', kind: 'thing', count: 12 },
            { module: null, kind: 'sensor', count: 0 },
          ],
        }),
      )
      renderDashboard()

      expect(await screen.findByRole('link', { name: /Dinge gesamt: 0/ })).toBeInTheDocument()
      expect(screen.queryByText('Einrichtung läuft')).not.toBeInTheDocument()
      expect(
        screen.queryByRole('heading', { name: 'Richte deinen Betriebshof ein' }),
      ).not.toBeInTheDocument()
    })

    it('keeps the page without a checklist when the step source throws', async () => {
      vi.spyOn(console, 'error').mockImplementation(() => undefined)
      state.setupThrows = true
      renderDashboard()

      expect(await screen.findByRole('heading', { level: 1 })).toBeInTheDocument()
      expect(screen.queryByText('Einrichtung läuft')).not.toBeInTheDocument()
      expect(
        screen.queryByRole('heading', { name: 'Richte deinen Betriebshof ein' }),
      ).not.toBeInTheDocument()
    })

    it('holds the sections back until the setup is known', async () => {
      withSituationMap()
      state.setupRights = new Set(['vehicle:create'])
      let asked = false
      let answer: () => void = () => undefined
      const answered = new Promise<void>((resolve) => {
        answer = resolve
      })
      server.use(
        http.get('*/v1/dashboard', async () => {
          asked = true
          await answered
          return HttpResponse.json({
            figures: [],
            attention: [],
            totals: [{ module: null, kind: 'vehicle', count: 0 }],
          })
        }),
      )
      renderDashboard()

      expect(await screen.findByRole('heading', { level: 1 })).toBeInTheDocument()
      await waitFor(() => expect(asked).toBe(true))
      expect(screen.queryAllByRole('heading', { level: 2 })).toEqual([])

      answer()
      await screen.findByRole('heading', { name: 'Richte deinen Betriebshof ein' })
      expect(sectionHeadings()).toEqual(['Richte deinen Betriebshof ein'])
    })

    it('shows the sections when a source of the setup fails', async () => {
      withSituationMap()
      server.use(
        http.get('*/v1/users/me/organizations', () =>
          HttpResponse.json({ error: 'kaputt' }, { status: 500 }),
        ),
      )
      renderDashboard()

      expect(await screen.findByRole('heading', { name: 'Lagekarte' })).toBeInTheDocument()
      expect(
        screen.queryByRole('heading', { name: 'Richte deinen Betriebshof ein' }),
      ).not.toBeInTheDocument()
    })

    it('shows neither once the endpoint fails', async () => {
      respondWithDashboard(() => HttpResponse.json({ error: 'kaputt' }, { status: 500 }))
      state.setupRights = new Set(['vehicle:create'])
      renderDashboard()

      expect(await screen.findByRole('heading', { level: 1 })).toBeInTheDocument()
      expect(screen.queryByText('Einrichtung läuft')).not.toBeInTheDocument()
      expect(
        screen.queryByRole('heading', { name: 'Richte deinen Betriebshof ein' }),
      ).not.toBeInTheDocument()
    })
  })

  describe('setup messages', () => {
    const memoryOfOrg = () => memoryKey(DEMO_USER_ID, 'org-1')
    const remember = (memory: Partial<SetupMemory>) =>
      writeMemory(memoryOfOrg(), {
        seen: [],
        known: ['objects:alpha', 'station', 'vehicle'],
        dismissed: false,
        finished: false,
        ...memory,
      })
    const totals = (counts: { thing?: number; station?: number; vehicle?: number }) =>
      respondWithDashboard(() =>
        HttpResponse.json({
          figures: [],
          attention: [],
          totals: [
            { module: 'alpha', kind: 'thing', count: counts.thing ?? 0 },
            { module: null, kind: 'station', count: counts.station ?? 0 },
            { module: null, kind: 'vehicle', count: counts.vehicle ?? 0 },
          ],
        }),
      )
    const town = () => screen.getByTestId('setup-town')
    const townDone = () =>
      (state.town?.sceneSteps ?? state.town?.steps ?? [])
        .filter(({ done }) => done)
        .map(({ key }) => key)
    const message = () => within(town()).queryByRole('button', { name: 'Weiter' })

    beforeEach(() => {
      setManifests(probeModule('alpha', { dashboard: { setupStep: probeSetupStep('alpha') } }))
      state.setupRights = new Set(['thing:create', 'vehicle:create', 'start_point:create'])
    })

    it('celebrates a step done since the last visit without a reload, once', async () => {
      const queryClient = new QueryClient({
        defaultOptions: { queries: { retry: false, staleTime: 60_000 } },
      })
      totals({})
      const first = renderDashboard(queryClient)
      await screen.findByRole('heading', { name: 'Richte deinen Betriebshof ein' })
      expect(message()).not.toBeInTheDocument()
      first.unmount()

      totals({ vehicle: 1 })
      const second = renderDashboard(queryClient)

      expect(await within(town()).findByText('Das erste Fahrzeug steht bereit.')).toBeVisible()
      expect(town()).toHaveAttribute('data-focus', 'vehicle')
      await userEvent.click(within(town()).getByRole('button', { name: 'Weiter' }))
      expect(message()).not.toBeInTheDocument()
      expect(town()).toHaveAttribute('data-focus', '')
      expect(readMemory(memoryOfOrg())?.seen).toContain('vehicle')
      second.unmount()

      renderDashboard(queryClient)
      await screen.findByRole('heading', { name: 'Richte deinen Betriebshof ein' })
      expect(message()).not.toBeInTheDocument()
    })

    it('ends a message after its time and stores it as seen', async () => {
      vi.useFakeTimers({ shouldAdvanceTime: true })
      remember({})
      totals({ station: 1 })
      renderDashboard()

      await within(await screen.findByTestId('setup-town')).findByText(
        'Die Station steht. Hier starten und enden eure Touren.',
      )
      act(() => {
        vi.advanceTimersByTime(5000)
      })

      expect(message()).not.toBeInTheDocument()
      expect(readMemory(memoryOfOrg())?.seen).toEqual(['station'])
    })

    it('runs two celebrations one after the other in list order', async () => {
      remember({})
      totals({ station: 1, vehicle: 1 })
      renderDashboard()

      const stage = await screen.findByTestId('setup-town')
      expect(
        await within(stage).findByText('Die Station steht. Hier starten und enden eure Touren.'),
      ).toBeVisible()
      expect(
        within(stage).getByRole('link', { name: 'Nächster Schritt: Prüfobjekt' }),
      ).toBeVisible()
      await userEvent.click(within(stage).getByRole('button', { name: 'Weiter' }))

      expect(await within(stage).findByText('Das erste Fahrzeug steht bereit.')).toBeVisible()
      expect(stage).toHaveAttribute('data-focus', 'vehicle')
    })

    it('announces a newly switched on module before celebrating its step', async () => {
      remember({ seen: ['station'], known: ['station', 'vehicle'] })
      totals({ thing: 4, station: 1 })
      renderDashboard()

      const stage = await screen.findByTestId('setup-town')
      expect(await within(stage).findByText('Neu in deiner Stadt: Probe')).toBeVisible()
      expect(within(stage).getByText('Die Prüfung zieht in die Stadt.')).toBeVisible()
      expect(stage).toHaveAttribute('data-focus', 'objects:alpha')
      expect(townDone()).toEqual(['station'])

      await userEvent.click(within(stage).getByRole('button', { name: 'Weiter' }))
      expect(await within(stage).findByText('Die Dinge stehen.')).toBeVisible()
      expect(townDone()).toEqual(['objects:alpha', 'station'])
      expect(readMemory(memoryOfOrg())?.known).toContain('objects:alpha')
    })

    it('announces a module that arrives with the last step before its celebration and the finale', async () => {
      remember({ seen: ['station', 'vehicle'], known: ['station', 'vehicle'] })
      totals({ thing: 4, station: 1, vehicle: 1 })
      renderDashboard()

      const stage = await screen.findByTestId('setup-town')
      expect(await within(stage).findByText('Neu in deiner Stadt: Probe')).toBeVisible()
      await userEvent.click(within(stage).getByRole('button', { name: 'Weiter' }))
      expect(await within(stage).findByText('Die Dinge stehen.')).toBeVisible()
      await userEvent.click(within(stage).getByRole('button', { name: 'Weiter' }))

      expect(await screen.findByRole('heading', { name: 'Deine Stadt läuft' })).toBeVisible()
    })

    it('holds a celebrated piece back until the town is ready, then raises it', async () => {
      state.townWaits = true
      remember({})
      totals({ station: 1 })
      renderDashboard()

      await screen.findByTestId('setup-town')
      await waitFor(() => expect(state.town?.steps).toHaveLength(4))
      expect(townDone()).toEqual([])
      expect(state.town?.steps.find(({ key }) => key === 'station')?.done).toBe(true)
      expect(message()).not.toBeInTheDocument()
      expect(within(screen.getByRole('list')).getByText('Erledigt')).toBeInTheDocument()

      act(() => state.town?.onReady?.())

      expect(
        await within(town()).findByText('Die Station steht. Hier starten und enden eure Touren.'),
      ).toBeVisible()
      expect(townDone()).toEqual(['station'])
      expect(town()).toHaveAttribute('data-focus', 'station')
    })

    it('keeps the keyboard focus on "Weiter" from one message to the next and hands it to the finale', async () => {
      remember({ seen: ['objects:alpha'] })
      totals({ thing: 2, station: 1, vehicle: 1 })
      renderDashboard()

      const stage = await screen.findByTestId('setup-town')
      await within(stage).findByText('Die Station steht. Hier starten und enden eure Touren.')
      within(stage).getByRole('button', { name: 'Weiter' }).focus()
      await userEvent.keyboard('{Enter}')

      await within(stage).findByText('Das erste Fahrzeug steht bereit.')
      expect(within(stage).getByRole('button', { name: 'Weiter' })).toHaveFocus()
      await userEvent.keyboard('{Enter}')

      expect(await screen.findByRole('button', { name: 'Zur Startseite' })).toHaveFocus()
    })

    it('hands the keyboard focus to the row of the celebrated step when no message follows, camera back at the overview', async () => {
      remember({})
      totals({ station: 1 })
      renderDashboard()

      const stage = await screen.findByTestId('setup-town')
      await within(stage).findByText('Die Station steht. Hier starten und enden eure Touren.')
      within(stage).getByRole('button', { name: 'Weiter' }).focus()
      await userEvent.keyboard('{Enter}')

      const list = screen.getByRole('list')
      await waitFor(() =>
        expect(
          within(list).getByRole('button', { name: 'Station anlegen' }).closest('li'),
        ).toHaveFocus(),
      )
      expect(state.town?.hovered).toBeNull()
      expect(town()).toHaveAttribute('data-focus', '')
    })

    it('lets the next message run out by itself after a mouse click on "Weiter"', async () => {
      vi.useFakeTimers({ shouldAdvanceTime: true })
      const user = userEvent.setup({ advanceTimers: vi.advanceTimersByTime })
      remember({ seen: ['objects:alpha'] })
      totals({ thing: 2, station: 1, vehicle: 1 })
      renderDashboard()

      const stage = await screen.findByTestId('setup-town')
      await within(stage).findByText('Die Station steht. Hier starten und enden eure Touren.')
      await user.click(within(stage).getByRole('button', { name: 'Weiter' }))
      await within(stage).findByText('Das erste Fahrzeug steht bereit.')
      await user.unhover(within(stage).getByRole('button', { name: 'Weiter' }))
      expect(within(stage).getByRole('button', { name: 'Weiter' })).not.toHaveFocus()

      act(() => {
        vi.advanceTimersByTime(5000)
      })

      expect(await screen.findByRole('heading', { name: 'Deine Stadt läuft' })).toBeVisible()
      expect(screen.getByRole('button', { name: 'Zur Startseite' })).not.toHaveFocus()
    })

    it('lets the town know whether the pointer is over the whole setup', async () => {
      remember({})
      totals({})
      renderDashboard()

      const section = await screen.findByRole('region', { name: 'Richte deinen Betriebshof ein' })
      await screen.findByTestId('setup-town')
      await userEvent.hover(within(section).getByRole('progressbar'))
      await waitFor(() => expect(state.pointerInside?.current).toBe(true))
    })

    it('closes with the checklist X and offers "Rückgängig" while the last celebration runs', async () => {
      remember({ seen: ['objects:alpha', 'station'] })
      totals({ thing: 2, station: 1, vehicle: 1 })
      renderDashboard()
      const stage = await screen.findByTestId('setup-town')
      await within(stage).findByText('Das erste Fahrzeug steht bereit.')

      const checklist = screen.getByRole('region', { name: 'Richte deinen Betriebshof ein' })
      await userEvent.click(
        within(checklist).getByRole('button', { name: 'Einrichtung schließen' }),
      )

      expect(
        screen.queryByRole('heading', { name: 'Richte deinen Betriebshof ein' }),
      ).not.toBeInTheDocument()
      expect(await screen.findByText('Einrichtung geschlossen')).toBeInTheDocument()
      expect(readMemory(memoryOfOrg())).toMatchObject({ dismissed: true, finished: false })

      await userEvent.click(screen.getByRole('button', { name: 'Rückgängig' }))
      expect(
        await within(await screen.findByTestId('setup-town')).findByText(
          'Das erste Fahrzeug steht bereit.',
        ),
      ).toBeVisible()
    })

    it('shows the finale after the last celebration, once', async () => {
      remember({ seen: ['objects:alpha', 'station'] })
      totals({ thing: 2, station: 1, vehicle: 1 })
      const first = renderDashboard()

      const stage = await screen.findByTestId('setup-town')
      expect(await within(stage).findByText('Das erste Fahrzeug steht bereit.')).toBeVisible()
      expect(screen.getByRole('heading', { name: 'Richte deinen Betriebshof ein' })).toBeVisible()
      await userEvent.click(within(stage).getByRole('button', { name: 'Weiter' }))

      const finale = await screen.findByRole('region', { name: 'Deine Stadt läuft' })
      expect(within(finale).getByTestId('setup-town')).toBeInTheDocument()
      expect(readMemory(memoryOfOrg())?.finished).toBe(true)

      await userEvent.click(screen.getByRole('button', { name: 'Zur Startseite' }))
      expect(screen.queryByRole('heading', { name: 'Deine Stadt läuft' })).not.toBeInTheDocument()
      expect(screen.queryByTestId('setup-town')).not.toBeInTheDocument()
      first.unmount()

      renderDashboard()
      expect(await screen.findByRole('heading', { level: 1 })).toBeInTheDocument()
      await waitFor(() => expect(screen.queryByTestId('setup-town')).not.toBeInTheDocument())
      expect(screen.queryByRole('heading', { name: 'Deine Stadt läuft' })).not.toBeInTheDocument()
    })

    it('brings the last celebration and the finale back after leaving during it', async () => {
      remember({ seen: ['objects:alpha', 'station'] })
      totals({ thing: 2, station: 1, vehicle: 1 })
      const first = renderDashboard()
      expect(
        await within(await screen.findByTestId('setup-town')).findByText(
          'Das erste Fahrzeug steht bereit.',
        ),
      ).toBeVisible()
      expect(readMemory(memoryOfOrg())?.finished).toBe(false)
      first.unmount()

      const second = renderDashboard()
      const stage = await screen.findByTestId('setup-town')
      expect(await within(stage).findByText('Das erste Fahrzeug steht bereit.')).toBeVisible()
      await userEvent.click(within(stage).getByRole('button', { name: 'Weiter' }))
      expect(await screen.findByRole('heading', { name: 'Deine Stadt läuft' })).toBeVisible()
      expect(readMemory(memoryOfOrg())?.finished).toBe(true)
      second.unmount()

      renderDashboard()
      expect(await screen.findByRole('heading', { level: 1 })).toBeInTheDocument()
      await waitFor(() => expect(screen.queryByTestId('setup-town')).not.toBeInTheDocument())
      expect(screen.queryByRole('heading', { name: 'Deine Stadt läuft' })).not.toBeInTheDocument()
    })

    it('still celebrates and reaches the finale when the town fails', async () => {
      vi.spyOn(console, 'error').mockImplementation(() => undefined)
      state.townThrows = true
      remember({ seen: ['objects:alpha', 'station'] })
      totals({ thing: 2, station: 1, vehicle: 1 })
      const { container } = renderDashboard()

      expect(await screen.findByText('Das erste Fahrzeug steht bereit.')).toBeVisible()
      expect(container.querySelector('img[src*="szene-giesswagen"]')).toBeInTheDocument()
      await userEvent.click(screen.getByRole('button', { name: 'Weiter' }))

      expect(await screen.findByRole('heading', { name: 'Deine Stadt läuft' })).toBeVisible()
      expect(readMemory(memoryOfOrg())?.seen).toContain('vehicle')
      expect(readMemory(memoryOfOrg())?.finished).toBe(true)
    })

    it('ends the finale with the X for good, without an undo', async () => {
      remember({ seen: ['objects:alpha', 'station'] })
      totals({ thing: 2, station: 1, vehicle: 1 })
      renderDashboard()
      const stage = await screen.findByTestId('setup-town')
      await userEvent.click(await within(stage).findByRole('button', { name: 'Weiter' }))

      const finale = await screen.findByRole('region', { name: 'Deine Stadt läuft' })
      await userEvent.click(within(finale).getByRole('button', { name: 'Einrichtung schließen' }))

      expect(screen.queryByRole('heading', { name: 'Deine Stadt läuft' })).not.toBeInTheDocument()
      expect(screen.queryByText('Einrichtung geschlossen')).not.toBeInTheDocument()
      expect(readMemory(memoryOfOrg())).toMatchObject({ finished: true, dismissed: false })
    })

    it('shows a finished tenant without memory no setup at all and remembers it as finished', async () => {
      totals({ thing: 2, station: 1, vehicle: 1 })
      renderDashboard()

      expect(await screen.findByRole('heading', { level: 1 })).toBeInTheDocument()
      await waitFor(() =>
        expect(readMemory(memoryOfOrg())).toEqual({
          seen: ['objects:alpha', 'station', 'vehicle'],
          known: ['objects:alpha', 'station', 'vehicle'],
          dismissed: false,
          finished: true,
        }),
      )
      expect(screen.queryByTestId('setup-town')).not.toBeInTheDocument()
      expect(screen.queryByRole('heading', { name: 'Deine Stadt läuft' })).not.toBeInTheDocument()
    })

    it('shows the finale after the last mandatory step although the sensor step is still open', async () => {
      state.setupRights.add('sensor:create')
      remember({ seen: ['objects:alpha', 'station'] })
      respondWithDashboard(() =>
        HttpResponse.json({
          figures: [],
          attention: [],
          totals: [
            { module: 'alpha', kind: 'thing', count: 2 },
            { module: null, kind: 'station', count: 1 },
            { module: null, kind: 'vehicle', count: 1 },
            { module: null, kind: 'sensor', count: 0 },
          ],
        }),
      )
      renderDashboard()

      const stage = await screen.findByTestId('setup-town')
      await within(stage).findByText('Das erste Fahrzeug steht bereit.')
      expect(
        within(stage).queryByRole('link', { name: /Nächster Schritt/ }),
      ).not.toBeInTheDocument()
      await userEvent.click(within(stage).getByRole('button', { name: 'Weiter' }))

      expect(await screen.findByRole('heading', { name: 'Deine Stadt läuft' })).toBeVisible()
    })

    it('announces the finale through a live region that is there before it', async () => {
      remember({ seen: ['objects:alpha', 'station'] })
      totals({ thing: 2, station: 1, vehicle: 1 })
      renderDashboard()

      const stage = await screen.findByTestId('setup-town')
      await within(stage).findByText('Das erste Fahrzeug steht bereit.')
      const region = screen.getByRole('status')
      expect(region).toBeEmptyDOMElement()
      await userEvent.click(within(stage).getByRole('button', { name: 'Weiter' }))

      await screen.findByRole('heading', { name: 'Deine Stadt läuft' })
      expect(screen.getByRole('status')).toBe(region)
      expect(within(region).getByText('Deine Stadt läuft')).toBeInTheDocument()
      expect(
        within(region).getByText(
          'Alles ist eingerichtet. Ab jetzt zeigt dir die Startseite jeden Morgen, was ansteht und wo es brennt.',
        ),
      ).toBeInTheDocument()
    })
  })

  describe('with a planning module', () => {
    beforeEach(() => {
      setManifests(probeModule('alpha', { dashboard, planning: probePlanning() }))
      respondWithPlans(plansOf([activePlan]))
    })

    it('shows the plans of today as a figure and a list, without create right no action', async () => {
      state.permissions = new Set(['thing:read', 'probe_plan:read'])
      renderDashboard()

      expect(
        await screen.findByRole('link', {
          name: 'Einsatzpläne heute: 1, 1 aktiv, 0 geplant, Liste öffnen',
        }),
      ).toBeInTheDocument()
      expect(screen.getByRole('heading', { name: 'Heute' })).toBeInTheDocument()
      expect(await screen.findByText('Kurpark und Friedhof')).toBeInTheDocument()
      expect(screen.queryByRole('link', { name: 'Plan anlegen' })).not.toBeInTheDocument()
    })

    it('offers "Plan anlegen" with the create right', async () => {
      state.permissions = new Set(['thing:read', 'probe_plan:read', 'probe_plan:create'])
      renderDashboard()

      expect(await screen.findByRole('link', { name: 'Plan anlegen' })).toHaveAttribute(
        'href',
        '/plans/new',
      )
    })

    it('keeps the day overview below the own plans for a planner', async () => {
      state.permissions = new Set(['thing:read', 'probe_plan:read', 'probe_plan:update'])
      server.use(http.get('*/v1/users/me/plans', () => HttpResponse.json([activePlan])))
      renderDashboard()

      const mine = await screen.findByRole('heading', { name: 'Meine Einsätze' })
      const today = screen.getByRole('heading', { name: 'Heute' })
      expect(mine.compareDocumentPosition(today) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()
    })

    it('shows a driver only the own plans, without the day overview', async () => {
      state.permissions = new Set(['thing:read', 'probe_plan:read'])
      server.use(http.get('*/v1/users/me/plans', () => HttpResponse.json([activePlan])))
      renderDashboard()

      expect(await screen.findByRole('heading', { name: 'Meine Einsätze' })).toBeInTheDocument()
      expect(screen.queryByRole('heading', { name: 'Heute' })).not.toBeInTheDocument()
    })

    it('leaves the plans out without the read right', async () => {
      renderDashboard()

      expect(await screen.findByText('Ding A')).toBeInTheDocument()
      expect(screen.queryByText('Einsatzpläne heute')).not.toBeInTheDocument()
      expect(screen.queryByRole('heading', { name: 'Heute' })).not.toBeInTheDocument()
    })

    it('never counts zero plans when the plan list fails', async () => {
      state.permissions = new Set(['thing:read', 'probe_plan:read'])
      respondWithPlans(() => HttpResponse.json({ error: 'kaputt' }, { status: 500 }))
      renderDashboard()

      expect(
        await screen.findByText(/Die Einsatzpläne von heute konnten nicht geladen werden/),
      ).toBeInTheDocument()
      expect(screen.getByText('Dinge gesamt')).toBeInTheDocument()
      expect(screen.queryByText('Einsatzpläne heute')).not.toBeInTheDocument()
      expect(screen.queryByText('Für heute ist kein Einsatz geplant.')).not.toBeInTheDocument()
    })
  })

  describe('situation map', () => {
    const ThrowingLayer = () => {
      throw new Error('layer broke')
    }
    const WorkingLayer = () => <div data-testid="working-layer" />

    beforeEach(() => {
      vi.spyOn(console, 'error').mockImplementation(() => undefined)
      activate('alpha', 'gamma')
      setManifests(
        withMap(probeModule('alpha', { dashboard }), ThrowingLayer),
        withMap(probeModule('gamma'), WorkingLayer),
      )
    })

    it('keeps the map and the other layers when one layer throws', async () => {
      renderDashboard()

      expect(await screen.findByTestId('working-layer')).toBeInTheDocument()
      expect(screen.getByRole('img', { name: 'Lagekarte deines Gebiets' })).toBeInTheDocument()
      expect(screen.getByText('Ding A')).toBeInTheDocument()
    })

    it('keeps the page when the map itself fails', async () => {
      state.mapThrows = true
      renderDashboard()

      expect(await screen.findByRole('heading', { name: 'Lagekarte' })).toBeInTheDocument()
      expect(await screen.findByText('Ding A')).toBeInTheDocument()
      expect(screen.getByRole('link', { name: 'Große Karte öffnen' })).toBeInTheDocument()
      expect(
        screen.queryByRole('img', { name: 'Lagekarte deines Gebiets' }),
      ).not.toBeInTheDocument()
    })
  })
})
