import { beforeEach, describe, expect, it, vi } from 'vitest'
import { render, screen } from '@testing-library/react'
import type { ReactNode } from 'react'
import { DataHealth, SensorStatus, SensorTypeResponse } from '@green-ecolution/backend-client'
import SensorCard from './SensorCard'
import type { Sensor } from '@green-ecolution/module-kit/api/backendApi'

import type { ModuleManifest } from '@green-ecolution/module-kit/modules/types'
import {
  probeInventoryModule,
  probeTaskModule,
} from '@green-ecolution/module-kit/testing/probeManifest'

const target = { module: 'probe', kind: 'probe', id: 'p-1' }

const { activeManifests } = vi.hoisted(() => ({
  activeManifests: { current: [] as ModuleManifest[] },
}))

vi.mock('@green-ecolution/module-kit/modules/useActiveModules', () => ({
  useActiveModules: () => ({ manifests: activeManifests.current, isActive: () => true }),
}))

vi.mock('@tanstack/react-router', () => ({
  Link: ({ children }: { children: ReactNode }) => <a href="/">{children}</a>,
}))

const sensorFixture = (overrides: Partial<Sensor> = {}): Sensor => ({
  id: 'eui-a81758fffe0c3b52',
  organizationId: 'org-1',
  sensorType: SensorTypeResponse.Lorawan,
  status: SensorStatus.Online,
  dataHealth: DataHealth.Ok,
  implausibleRecent: 0,
  model: { id: 'model-1', name: 'TEROS 12', abilities: [] },
  createdAt: '2024-01-01T00:00:00Z',
  updatedAt: '2024-01-01T00:00:00Z',
  ...overrides,
})

describe('SensorCard', () => {
  beforeEach(() => {
    activeManifests.current = []
  })

  it('the_sensor_card_shows_the_task_line_under_the_label', () => {
    activeManifests.current = [probeInventoryModule(), probeTaskModule()]
    const item = { module: 'stock', kind: 'item', id: 'i-1' }
    const taskStates = new Map([['chore', { 'i-1': { status: 'late' } }]])

    render(
      <SensorCard
        sensor={sensorFixture({ target: item, targetLabel: 'Regal 4' })}
        taskStates={taskStates}
        query=""
      />,
    )

    const label = screen.getByText('Regal 4')
    const line = screen.getByText('chore:late')
    expect(label.compareDocumentPosition(line) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()
  })

  it('shows_no_task_line_while_the_task_is_inactive', () => {
    const item = { module: 'stock', kind: 'item', id: 'i-1' }

    render(<SensorCard sensor={sensorFixture({ target: item, targetLabel: 'Regal 4' })} />)

    expect(screen.queryByText(/^chore:/)).not.toBeInTheDocument()
  })

  it('adds_no_wrapper_for_a_target_no_task_contributes_to', () => {
    const item = { module: 'stock', kind: 'item', id: 'i-1' }
    const { container } = render(<SensorCard sensor={sensorFixture({ target: item })} />)

    expect(container.querySelector('a')?.children).toHaveLength(2)
  })

  it('marks the search match in the EUI', () => {
    render(<SensorCard sensor={sensorFixture({ id: 'eui-a81758fffe0c3b52' })} query="a81758" />)

    expect(screen.getByText('a81758').tagName).toBe('MARK')
  })

  it('names the placement the module reports for the target', () => {
    render(<SensorCard sensor={sensorFixture({ target, targetLabel: 'Hafenspitze' })} query="" />)

    expect(screen.getByText('Hafenspitze')).toBeInTheDocument()
  })

  it('marks the search match in the placement name', () => {
    render(
      <SensorCard sensor={sensorFixture({ target, targetLabel: 'Hafenspitze' })} query="hafen" />,
    )

    expect(screen.getByText('Hafen').tagName).toBe('MARK')
  })

  it('omits the placement line when the module reports no label', () => {
    render(<SensorCard sensor={sensorFixture({ target, targetLabel: null })} query="" />)

    expect(screen.queryByText(/Einsatzort/)).not.toBeInTheDocument()
  })

  it('says whether the sensor is linked', () => {
    const { rerender } = render(<SensorCard sensor={sensorFixture({ target })} query="" />)
    expect(screen.getByText('Verknüpft')).toBeInTheDocument()

    rerender(<SensorCard sensor={sensorFixture({ target: null })} query="" />)
    expect(screen.getByText('Nicht verknüpft')).toBeInTheDocument()
  })

  it('shows a quality warning badge for a sensor under data-quality suspicion', () => {
    render(<SensorCard sensor={sensorFixture({ dataHealth: DataHealth.Suspect })} query="" />)

    expect(screen.getByText(/Datenqualität prüfen/i)).toBeInTheDocument()
  })
})
