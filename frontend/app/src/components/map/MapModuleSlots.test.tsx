import { Suspense, type ReactNode } from 'react'
import { describe, expect, it, vi } from 'vitest'
import { render, screen, waitFor } from '@testing-library/react'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { http, HttpResponse } from 'msw'
import { z } from 'zod'
import { server } from '@green-ecolution/module-kit/testing/mocks/server'
import type { ModuleManifest } from '@green-ecolution/module-kit/modules/types'

// The real session needs OIDC settings the test environment does not have.
vi.mock('@green-ecolution/module-kit/lib/auth/session', () => ({
  getAuthSession: () => ({ getAccessToken: () => Promise.resolve(null) }),
}))

vi.mock('@green-ecolution/module-kit/modules/registry', async () => {
  const { probeModule } = await import('@green-ecolution/module-kit/testing/probeManifest')
  const probe = (key: string): ModuleManifest => ({
    ...probeModule(key),
    map: {
      permissions: [],
      searchSchema: z.object({}),
      interactiveLayerIds: [],
      Overview: () => <p>{key} overview</p>,
      Toolbar: () => <p>{key} toolbar</p>,
      Overlay: () => <p>{key} overlay</p>,
    },
  })
  return { moduleManifests: [probe('alpha'), probe('beta')] }
})

const { MapOverlays, MapOverviews, MapToolbars } = await import('./MapModuleSlots')

const renderWithActive = (active: string[], ui: ReactNode) => {
  server.use(
    http.get('*/v1/modules', () =>
      HttpResponse.json({
        modules: [
          { key: 'alpha', kind: 'task' },
          { key: 'beta', kind: 'task' },
        ],
        organizations: [{ organizationId: 'org', active }],
      }),
    ),
  )
  const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } })
  render(
    <QueryClientProvider client={queryClient}>
      <Suspense fallback={<p>loading</p>}>{ui}</Suspense>
    </QueryClientProvider>,
  )
}

describe('MapOverviews', () => {
  it('renders the overview of an active module and not that of an inactive one', async () => {
    renderWithActive(['alpha'], <MapOverviews />)

    expect(await screen.findByText('alpha overview')).toBeInTheDocument()
    expect(screen.queryByText('beta overview')).not.toBeInTheDocument()
  })

  it('renders no overview when no module is active', async () => {
    renderWithActive([], <MapOverviews />)

    await waitFor(() => expect(screen.queryByText('loading')).not.toBeInTheDocument())
    expect(screen.queryByText(/overview/)).not.toBeInTheDocument()
  })
})

describe('MapToolbars', () => {
  it('renders the toolbar of active modules only', async () => {
    renderWithActive(['beta'], <MapToolbars />)

    expect(await screen.findByText('beta toolbar')).toBeInTheDocument()
    expect(screen.queryByText('alpha toolbar')).not.toBeInTheDocument()
  })

  // Below lg the bar floats over the map; a toolbar placing itself would cover the other one.
  it('stacks the toolbars of all active modules in one floating bar', async () => {
    renderWithActive(['alpha', 'beta'], <MapToolbars />)

    const alpha = await screen.findByText('alpha toolbar')
    const beta = screen.getByText('beta toolbar')
    const bar = alpha.parentElement
    expect(beta.parentElement).toBe(bar)
    expect(bar).toHaveClass('absolute', 'flex-col', 'lg:static')
    expect(alpha.compareDocumentPosition(beta) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()
  })
})

describe('MapToolbars touch handling', () => {
  // The bar ignores pointer events below lg so the map stays pannable; its controls opt back in.
  it.each(['a', 'button', 'input', 'select', 'label', 'textarea', '[role=button]'])(
    'lets %s take touches',
    async (control) => {
      renderWithActive(['alpha'], <MapToolbars />)

      const bar = (await screen.findByText('alpha toolbar')).parentElement
      const reEnabled = /\[((?:&_[^\s]+?,?)+)\]:pointer-events-auto/.exec(bar?.className ?? '')?.[1]
      expect(reEnabled?.split(',')).toContain(`&_${control}`)
    },
  )
})

describe('MapOverlays', () => {
  it('renders the overlay of active modules only', async () => {
    renderWithActive(['alpha', 'beta'], <MapOverlays />)

    expect(await screen.findByText('alpha overlay')).toBeInTheDocument()
    expect(screen.getByText('beta overlay')).toBeInTheDocument()
  })
})
