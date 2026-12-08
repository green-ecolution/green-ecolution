import type { ReactNode } from 'react'
import { describe, it, expect, vi, beforeEach } from 'vitest'
import type { DataStatisticsResponse } from '@green-ecolution/backend-client'
import { probeManifest } from '@green-ecolution/module-kit/testing/planningManifest'
import {
  probeInventoryModule,
  probeKey,
  probeModule,
  probeTaskModule,
} from '@green-ecolution/module-kit/testing/probeManifest'
import { render, screen } from '@green-ecolution/module-kit/testing/utils'
import type { ModuleManifest } from '@green-ecolution/module-kit/modules/types'

const alpha: ModuleManifest = {
  ...probeManifest('alpha', { plansLabelKey: probeKey('planning.plansLabel') }),
  statistics: {
    thing: {
      icon: () => null,
      labelKey: probeKey('statistics.thing.label'),
      chartLabelKey: probeKey('statistics.thing.chartLabel'),
      to: '/groups',
      hero: {
        companionKind: 'group',
        companionKey: probeKey('statistics.hero.managedIn'),
        linkLabelKey: probeKey('statistics.hero.viewAllLink'),
      },
    },
    group: {
      icon: () => null,
      labelKey: probeKey('statistics.group.label'),
      chartLabelKey: probeKey('statistics.group.chartLabel'),
      subtitleKey: probeKey('statistics.group.subtitle'),
      to: '/groups',
    },
  },
}

vi.mock('@tanstack/react-router', () => ({
  Link: ({ to, children }: { to: string; children: ReactNode }) => <a href={to}>{children}</a>,
}))

// recharts measures its container, which jsdom never lays out.
vi.mock('@green-ecolution/ui', async () => {
  const actual = await vi.importActual<typeof import('@green-ecolution/ui')>('@green-ecolution/ui')
  return { ...actual, ChartContainer: () => null }
})

const activeManifests = vi.fn((): ModuleManifest[] => [alpha])
vi.mock('@green-ecolution/module-kit/modules/useActiveModules', () => ({
  useActiveModules: () => ({ manifests: activeManifests(), isActive: () => true }),
}))

const { default: DataTabContent } = await import('./DataTabContent')

const stats: DataStatisticsResponse = {
  sensorCount: 4,
  vehicleCount: 2,
  planCount: 3,
  modules: [
    { module: 'alpha', kind: 'thing', count: 1200 },
    { module: 'alpha', kind: 'group', count: 30 },
    { module: 'beta', kind: 'box', count: 7 },
  ],
}

describe('DataTabContent', () => {
  beforeEach(() => activeManifests.mockReturnValue([alpha]))

  it('renders the module counts from the manifest statistics', () => {
    render(<DataTabContent statsData={stats} />)

    expect(screen.getByText('Dinge gesamt')).toBeInTheDocument()
    expect(screen.getByText('1.200')).toBeInTheDocument()
    expect(screen.getByText('in 30 Dinggruppen verwaltet')).toBeInTheDocument()
    expect(screen.getByText('Verwaltete Dinggruppen')).toBeInTheDocument()
    expect(screen.getByRole('link', { name: /Alle Dinggruppen ansehen/ })).toHaveAttribute(
      'href',
      '/groups',
    )
    expect(screen.getByText('1.239')).toBeInTheDocument()
    expect(screen.getByText('Prüfpläne')).toBeInTheDocument()
  })

  it('marks the plan figure with the icon of the plan board, whatever the module', () => {
    const { container } = render(<DataTabContent statsData={stats} />)

    expect(container.querySelector('.lucide-arrow-left-right')).not.toBeNull()
    expect(container.querySelector('.lucide-droplets')).toBeNull()
  })

  it('shows no module figures when the module is not active', () => {
    activeManifests.mockReturnValue([])
    render(<DataTabContent statsData={stats} />)

    expect(screen.queryByText('Dinge gesamt')).not.toBeInTheDocument()
    expect(screen.queryByText('Verwaltete Dinggruppen')).not.toBeInTheDocument()
    expect(screen.getByText('Aktive Messgeräte')).toBeInTheDocument()
    expect(screen.getByText('Einsatzpläne')).toBeInTheDocument()
  })

  it('renders a statistic of another module from its own manifest', () => {
    const beta = probeModule('beta', {
      statistics: {
        box: {
          icon: () => null,
          labelKey: probeKey('beta.label'),
          subtitleKey: 'info:data.stat.sensorsSubtitle',
          to: '/boxes',
        },
      },
    })
    activeManifests.mockReturnValue([beta])
    render(<DataTabContent statsData={stats} />)

    const link = screen.getAllByRole('link').find((a) => a.getAttribute('href') === '/boxes')
    expect(link).toHaveTextContent('Beta')
    expect(link).toHaveTextContent('Aktive Messgeräte')
  })

  describe('a companion of another module', () => {
    const stock: ModuleManifest = {
      ...probeInventoryModule(),
      statistics: {
        item: {
          icon: () => null,
          labelKey: probeKey('statistics.thing.label'),
          to: '/stock',
          hero: {},
        },
      },
    }
    const chore: ModuleManifest = {
      ...probeTaskModule(),
      statistics: {
        run: {
          icon: () => null,
          labelKey: probeKey('statistics.group.label'),
          subtitleKey: probeKey('statistics.group.subtitle'),
          to: '/groups',
          companionOf: {
            module: 'stock',
            kind: 'item',
            companionKey: probeKey('statistics.hero.managedIn'),
            linkLabelKey: probeKey('statistics.hero.viewAllLink'),
          },
        },
      },
    }
    const crossStats: DataStatisticsResponse = {
      ...stats,
      modules: [
        { module: 'stock', kind: 'item', count: 500 },
        { module: 'chore', kind: 'run', count: 12 },
      ],
    }

    it('the_companion_statistic_pairs_across_modules', () => {
      activeManifests.mockReturnValue([stock, chore])
      render(<DataTabContent statsData={crossStats} />)

      expect(screen.getByText('Dinge gesamt')).toBeInTheDocument()
      expect(screen.getByText('500')).toBeInTheDocument()
      expect(screen.getByText('in 12 Dinggruppen verwaltet')).toBeInTheDocument()
      expect(screen.getByRole('link', { name: /Alle Dinggruppen ansehen/ })).toHaveAttribute(
        'href',
        '/groups',
      )
    })

    it('the_hero_stands_alone_while_its_companion_module_is_off', () => {
      activeManifests.mockReturnValue([stock])
      render(<DataTabContent statsData={crossStats} />)

      expect(screen.getByText('Dinge gesamt')).toBeInTheDocument()
      expect(screen.queryByText(/Dinggruppen verwaltet/)).not.toBeInTheDocument()
      expect(
        screen.queryByRole('link', { name: /Alle Dinggruppen ansehen/ }),
      ).not.toBeInTheDocument()
    })
  })
})
