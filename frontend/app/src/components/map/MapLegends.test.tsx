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
  const { probeModule, probeKey, probeStockObjects, probeTaskModule, probeItemContribution } =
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
  const stock: ModuleManifest = {
    ...probe('stock', true),
    kind: { type: 'inventory' },
    objects: probeStockObjects,
  }
  const chore = (key: string, labelKey: string): ModuleManifest => ({
    ...probeTaskModule(),
    key,
    order: key === 'chore' ? 1 : 2,
    objectContributions: [
      {
        ...probeItemContribution,
        coloring: { ...probeItemContribution.coloring!, labelKey: probeKey(labelKey) },
      },
    ],
  })
  return {
    sortManifests: (manifests: ModuleManifest[]) => manifests,
    moduleManifests: [
      probe('alpha', true),
      probe('beta', true),
      probe('gamma', false),
      stock,
      chore('chore', 'chore.coloring'),
      chore('audit', 'chore.filter.status'),
    ],
  }
})

const { MapLegends, MapOverviews } = await import('./MapModuleSlots')
const { default: useMapViewStore } = await import('@green-ecolution/module-kit/store/mapViewStore')

const renderWithActive = (active: string[], ui: ReactNode) => {
  server.use(
    http.get('*/v1/modules', () =>
      HttpResponse.json({
        modules: [
          { key: 'alpha', kind: 'task' },
          { key: 'beta', kind: 'task' },
          { key: 'gamma', kind: 'task' },
          { key: 'stock', kind: 'inventory' },
          { key: 'chore', kind: 'task' },
          { key: 'audit', kind: 'task' },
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

  describe('of an inventory', () => {
    const open = async () =>
      userEvent.click(await screen.findByRole('button', { name: 'Legende anzeigen' }))

    it('shows_the_static_legend_while_no_task_colors', async () => {
      renderWithActive(['stock'], <MapLegends />)
      await open()
      expect(screen.getByText('Bestand')).toBeInTheDocument()
    })

    it('the_legend_follows_the_contributed_coloring', async () => {
      useMapViewStore.setState({ coloringChoices: {} })
      renderWithActive(['stock', 'chore', 'audit'], <MapLegends />)
      await open()
      expect(screen.getByText('Aufgabenstatus')).toBeInTheDocument()
      expect(screen.queryByText('Bestand')).not.toBeInTheDocument()
      expect(screen.queryByText('Status der Aufgabe')).not.toBeInTheDocument()
    })

    it('the_legend_follows_the_chosen_task', async () => {
      useMapViewStore.setState({ coloringChoices: { 'stock.item': 'audit' } })
      renderWithActive(['stock', 'chore', 'audit'], <MapLegends />)
      await open()
      expect(screen.getByText('Status der Aufgabe')).toBeInTheDocument()
      expect(screen.queryByText('Aufgabenstatus')).not.toBeInTheDocument()
    })
  })
})
