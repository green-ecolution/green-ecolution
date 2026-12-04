import { Suspense, type ReactNode } from 'react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { render, screen } from '@testing-library/react'
import { http, HttpResponse } from 'msw'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { server } from '@/test/mocks/server'

vi.mock('@tanstack/react-router', () => ({
  createFileRoute: () => (options: { component: unknown }) => options,
  Link: ({ children, to, ...rest }: { children?: ReactNode; to: string }) => (
    <a href={to} {...rest}>
      {children}
    </a>
  ),
}))

vi.mock('@/modules/registry', async () => {
  const { probeKey, probeModule } = await import('@/test/probeManifest')
  const dashboard = {
    figures: {
      thing_bad: {
        labelKey: probeKey('statistics.thing.label'),
        icon: () => null,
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
  return {
    moduleManifests: [probeModule('alpha', { dashboard }), probeModule('beta', { dashboard })],
  }
})

vi.mock('@/lib/auth/useCurrentUser', () => ({
  useCurrentUser: () => ({ firstName: 'Jana', lastName: 'Meier' }),
}))

// Neither `sensor:read` nor a right of the inactive module `beta`.
vi.mock('@/lib/auth/usePermissions', () => ({
  usePermissions: () => new Set(['thing:read']),
}))

const { Route } = await import('./dashboard')
const Dashboard = (Route as unknown as { component: () => React.JSX.Element }).component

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

const respondWith = (dashboard: () => Response) =>
  server.use(
    http.get('*/v1/dashboard', dashboard),
    http.get('*/v1/users/me/plans', () => HttpResponse.json([])),
    http.get('*/v1/users/me/organizations', () =>
      HttpResponse.json([{ id: 'org-1', name: 'Betriebshof', parent_id: null }]),
    ),
  )

const renderDashboard = () => {
  const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } })
  return render(
    <QueryClientProvider client={queryClient}>
      <Suspense fallback={null}>
        <Dashboard />
      </Suspense>
    </QueryClientProvider>,
  )
}

describe('/dashboard', () => {
  beforeEach(() => {
    // The generated client asks the auth session for a token; the demo session needs no OIDC settings.
    vi.stubEnv('VITE_AUTH_BYPASS', 'true')
    respondWith(() =>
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
    vi.useRealTimers()
    vi.unstubAllEnvs()
  })

  it('shows no sensor figure and nothing of a module the user cannot use', async () => {
    renderDashboard()

    expect(await screen.findByText('Ding A')).toBeInTheDocument()
    expect(screen.getByText('Dinge gesamt')).toBeInTheDocument()
    expect(screen.getAllByRole('link', { name: /Dinge gesamt/ })).toHaveLength(1)
    expect(screen.queryByText('Sensoren offline')).not.toBeInTheDocument()
    expect(screen.queryByText('Gruppe Nord')).not.toBeInTheDocument()
  })

  it('keeps the page when the dashboard endpoint fails', async () => {
    respondWith(() => HttpResponse.json({ error: 'kaputt' }, { status: 500 }))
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
})
