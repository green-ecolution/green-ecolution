import { describe, expect, it, vi } from 'vitest'
import { render, screen, within } from '@testing-library/react'
import type { ModuleSummary } from '@green-ecolution/backend-client'

vi.mock('@green-ecolution/module-kit/modules/registry', async () => {
  const { probeInventoryModule, probeTaskModule } =
    await import('@green-ecolution/module-kit/testing/probeManifest')
  return { moduleManifests: [probeTaskModule(), probeInventoryModule()] }
})

const { default: TenantTable } = await import('./TenantTable')

const row = {
  id: 'tbz',
  name: 'TBZ',
  subOrganizationCount: 0,
  memberCount: 1,
  modules: [
    { key: 'chore', released: true, enabled: true, ownReleased: true, requiredBy: [] },
    { key: 'stock', released: true, enabled: true, ownReleased: false, requiredBy: ['chore'] },
  ],
  sensorCount: null,
  vehicleCount: null,
  planCount: null,
}

const renderTable = (modules: ModuleSummary[]) =>
  render(
    <TenantTable
      rows={[row]}
      modules={modules}
      canRelease
      releasePending={false}
      pendingOpen={false}
      onOpen={() => undefined}
      onRelease={() => undefined}
    />,
  )

const STOCK: ModuleSummary = { key: 'stock', kind: 'inventory' }
const CHORE: ModuleSummary = { key: 'chore', kind: 'task', buildsOn: 'stock' }

describe('TenantTable module groups', () => {
  it('groups inventory before tasks and names what a task builds on', () => {
    renderTable([CHORE, STOCK])
    const groups = screen
      .getAllByRole('columnheader')
      .filter((cell) => cell.hasAttribute('colspan'))
    expect(groups.map((cell) => cell.textContent)).toEqual(['Bestand', 'Aufgabenbereiche'])
    const headers = screen.getAllByRole('columnheader').map((cell) => cell.textContent ?? '')
    expect(headers.findIndex((text) => text.includes('stock'))).toBeLessThan(
      headers.findIndex((text) => text.includes('chore')),
    )
    expect(screen.getByText('baut auf Bestand auf')).toBeInTheDocument()
  })

  it('shows no group row when only tasks exist', () => {
    renderTable([{ key: 'chore', kind: 'task' }])
    expect(screen.queryByText('Aufgabenbereiche')).not.toBeInTheDocument()
    expect(screen.queryByText(/baut auf/)).not.toBeInTheDocument()
  })

  it('renders a carried inventory as a fixed switch with its reason', () => {
    renderTable([CHORE, STOCK])
    const cells = within(screen.getAllByRole('row')[2]).getAllByRole('cell')
    const stockCell = cells.find((cell) => cell.textContent?.includes('Benötigt von'))
    expect(stockCell).toBeDefined()
    expect(within(stockCell!).getByRole('switch')).toBeDisabled()
    expect(stockCell).toHaveTextContent('Ohne Aufgabe gesperrt')
  })
})
