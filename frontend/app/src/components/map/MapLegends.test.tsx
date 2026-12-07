import { Suspense, type ReactNode } from 'react'
import { describe, expect, it, vi } from 'vitest'
import { render, screen, waitFor } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { http, HttpResponse } from 'msw'
import { z } from 'zod'
import { server } from '@green-ecolution/module-kit/testing/mocks/server'
import type { ModuleManifest } from '@green-ecolution/module-kit/modules/types'

vi.mock('@green-ecolution/module-kit/lib/auth/session', () => ({
  getAuthSession: () => ({ getAccessToken: () => Promise.resolve(null) }),
}))

vi.mock('@green-ecolution/module-kit/modules/registry', async () => {
  const { probeModule, probeKey } =
    await import('@green-ecolution/module-kit/testing/probeManifest')
  const probe = (key: string, legend: boolean): ModuleManifest => ({
    ...probeModule(key),
    map: {
      permissions: [],
      searchSchema: z.object({}),
      interactiveLayerIds: [],
      Overview: () => null,
      ...(legend && {
        legend: {
          headingKey: probeKey(`${key}.label`),
          coloring: {
            property: 'state',
            fallback: '#999',
            groups: [[{ value: 'a', color: '#f00', labelKey: probeKey(`${key}.description`) }]],
          },
        },
      }),
    },
  })
  return { moduleManifests: [probe('alpha', true), probe('beta', true), probe('gamma', false)] }
})

const { MapLegends, MapOverviews } = await import('./MapModuleSlots')

const renderWithActive = (active: string[], ui: ReactNode) => {
  server.use(
    http.get('*/v1/modules', () =>
      HttpResponse.json({
        modules: [
          { key: 'alpha', kind: 'task' },
          { key: 'beta', kind: 'task' },
          { key: 'gamma', kind: 'task' },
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

describe('MapLegends', () => {
  it('renders no button when no active module declares a legend', async () => {
    renderWithActive(['gamma'], <MapLegends />)

    await waitFor(() => expect(screen.queryByText('loading')).not.toBeInTheDocument())
    expect(screen.queryByRole('button')).not.toBeInTheDocument()
  })

  it('renders one heading for one legend', async () => {
    renderWithActive(['alpha', 'gamma'], <MapLegends />)

    await userEvent.click(await screen.findByRole('button', { name: 'Legende anzeigen' }))
    expect(screen.getByText('Alpha')).toBeInTheDocument()
    expect(screen.queryByText('Beta')).not.toBeInTheDocument()
  })

  it('renders both headings under one button', async () => {
    renderWithActive(['alpha', 'beta'], <MapLegends />)

    await userEvent.click(await screen.findByRole('button', { name: 'Legende anzeigen' }))
    expect(screen.getAllByRole('button')).toHaveLength(1)
    expect(screen.getByText('Alpha')).toBeInTheDocument()
    expect(screen.getByText('Beta')).toBeInTheDocument()
  })

  it('is part of the overview, so sub-routes do not show it', async () => {
    renderWithActive(['alpha'], <MapOverviews />)

    expect(await screen.findByRole('button', { name: 'Legende anzeigen' })).toBeInTheDocument()
  })
})
