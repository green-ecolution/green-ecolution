import type { ReactNode } from 'react'
import { describe, expect, it, vi } from 'vitest'
import { render, screen, within } from '@testing-library/react'
import type { DashboardAttentionResponse } from '@green-ecolution/backend-client'
import { probeKey, probeModule } from '@green-ecolution/module-kit/testing/probeManifest'
import type { AttentionSlot, ModuleManifest } from '@green-ecolution/module-kit/modules/types'

vi.mock('@tanstack/react-router', () => ({
  Link: ({
    children,
    to,
    params = {},
    ...rest
  }: {
    children?: ReactNode
    to: string
    params?: Record<string, string>
  }) => (
    <a href={to.replace(/\$(\w+)/g, (_, name: string) => params[name] ?? '')} {...rest}>
      {children}
    </a>
  ),
}))

const { AttentionList } = await import('./AttentionList')

const alphaSlot: AttentionSlot = {
  icon: () => null,
  kindLabelKey: probeKey('target.label'),
  reasonKey: probeKey('detail.title'),
  link: (id) => ({ to: '/things/$thingId', params: { thingId: id } }),
}

const alpha: ModuleManifest = probeModule('alpha', {
  dashboard: { attention: { thing_dry: alphaSlot } },
})

const thingRow = (label: string, id: string): DashboardAttentionResponse => ({
  label,
  module: 'alpha',
  organizationId: 'org-1',
  reasonCode: 'thing_dry',
  reasonValues: { number: 7 },
  severity: 'critical',
  target: { module: 'alpha', kind: 'thing', id },
  weight: 0.9,
})

const sensorRow: DashboardAttentionResponse = {
  label: 'Sensor 3',
  module: null,
  organizationId: 'org-1',
  reasonCode: 'sensor_offline',
  reasonValues: { hours: 5 },
  sensorId: 'eui-3',
  severity: 'warning',
  target: null,
  weight: 0.2,
}

describe('AttentionList', () => {
  it('renders one link per row with the state word next to the colour dot', () => {
    render(
      <AttentionList
        rows={[thingRow('Ding A', 'a-1'), thingRow('Ding B', 'b-1'), sensorRow]}
        manifests={[alpha]}
      />,
    )

    const links = screen.getAllByRole('link')
    expect(links).toHaveLength(3)
    expect(links[0]).toHaveAttribute('href', '/things/a-1')
    expect(links[2]).toHaveAttribute('href', '/sensors/eui-3')

    const critical = within(links[0]).getByText('Kritisch')
    expect(critical.firstElementChild).toHaveAttribute('aria-hidden', 'true')
    expect(critical.firstElementChild).toHaveClass('bg-red')
    expect(within(links[0]).getByText('Ding: 7')).toBeInTheDocument()

    const warning = within(links[2]).getByText('Warnung')
    expect(warning.firstElementChild).toHaveClass('bg-yellow')
    expect(within(links[2]).getByText('Seit 5 Stunden ohne Messwert')).toBeInTheDocument()
  })

  it('words the silence of a sensor in days from two days on', () => {
    render(
      <AttentionList
        rows={[
          { ...sensorRow, reasonValues: { hours: 47 }, sensorId: 'eui-47' },
          { ...sensorRow, reasonValues: { hours: 400 }, sensorId: 'eui-400' },
        ]}
        manifests={[]}
      />,
    )
    expect(screen.getByText('Seit 47 Stunden ohne Messwert')).toBeInTheDocument()
    expect(screen.getByText('Seit 16 Tagen ohne Messwert')).toBeInTheDocument()
  })

  it('words a sensor that never reported without hours', () => {
    render(
      <AttentionList
        rows={[{ ...sensorRow, reasonCode: 'sensor_never_reported', reasonValues: {} }]}
        manifests={[]}
      />,
    )
    expect(screen.getByText('Hat noch nie gemeldet')).toBeInTheDocument()
    expect(screen.queryByText(/\{/)).not.toBeInTheDocument()
  })

  it('shows the module state word in place of the neutral one', () => {
    const withState = (stateKey: AttentionSlot['stateKey']): ModuleManifest =>
      probeModule('alpha', {
        dashboard: { attention: { thing_dry: { ...alphaSlot, stateKey } } },
      })
    const { rerender } = render(
      <AttentionList
        rows={[thingRow('Ding A', 'a-1')]}
        manifests={[withState(probeKey('attention.state'))]}
      />,
    )
    expect(screen.getByText('Zu trocken')).toBeInTheDocument()
    expect(screen.queryByText('Kritisch')).not.toBeInTheDocument()

    const bySeverity = withState({
      critical: probeKey('attention.stateCritical'),
      warning: probeKey('attention.stateWarning'),
    })
    rerender(
      <AttentionList
        rows={[thingRow('Ding A', 'a-1'), { ...thingRow('Ding B', 'b-1'), severity: 'warning' }]}
        manifests={[bySeverity]}
      />,
    )
    expect(screen.getByText('Sehr trocken')).toBeInTheDocument()
    expect(screen.getByText('Leicht trocken')).toBeInTheDocument()
    expect(screen.queryByText('Warnung')).not.toBeInTheDocument()
  })

  it('words the title from the slot when it names one', () => {
    const titled = probeModule('alpha', {
      dashboard: {
        attention: { thing_dry: { ...alphaSlot, titleKey: probeKey('attention.title') } },
      },
    })
    render(<AttentionList rows={[thingRow('B-12', 'a-1')]} manifests={[titled]} />)
    expect(screen.getByText('Ding B-12')).toBeInTheDocument()
    expect(screen.queryByText('B-12')).not.toBeInTheDocument()
  })

  it('drops a row whose module offers no slot', () => {
    render(
      <AttentionList
        rows={[thingRow('Ding A', 'a-1'), { ...thingRow('Fremd', 'x-1'), module: 'beta' }]}
        manifests={[alpha]}
      />,
    )
    expect(screen.getAllByRole('link')).toHaveLength(1)
    expect(screen.queryByText('Fremd')).not.toBeInTheDocument()
  })

  it('names the organization only when the caller sees more than one', () => {
    const { rerender } = render(
      <AttentionList rows={[thingRow('Ding A', 'a-1')]} manifests={[alpha]} />,
    )
    expect(screen.queryByText(/Betriebshof Nord/)).not.toBeInTheDocument()

    rerender(
      <AttentionList
        rows={[thingRow('Ding A', 'a-1')]}
        manifests={[alpha]}
        organizationName={(id) => (id === 'org-1' ? 'Betriebshof Nord' : undefined)}
      />,
    )
    expect(screen.getByText(/Betriebshof Nord/)).toBeInTheDocument()
  })

  it('renders nothing when the list is empty', () => {
    const { container } = render(<AttentionList rows={[]} manifests={[alpha]} />)
    expect(container).toBeEmptyDOMElement()
  })

  it('renders nothing when no row resolves', () => {
    const { container } = render(
      <AttentionList
        rows={[{ ...thingRow('Fremd', 'x-1'), module: 'beta' }]}
        manifests={[alpha]}
      />,
    )
    expect(container).toBeEmptyDOMElement()
  })
})
