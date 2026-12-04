import { describe, it, expect, vi } from 'vitest'
import { render, screen } from '@testing-library/react'
import { PlanStatus } from '@green-ecolution/backend-client'
import { probePlanning } from '@green-ecolution/module-kit/testing/planningManifest'
import { planResponse } from '@green-ecolution/module-kit/testing/plans'

const users = [
  { id: 'u1', firstName: 'Max', lastName: 'Mustermann' },
  { id: 'u2', firstName: 'Erika', lastName: 'Musterfrau' },
]

vi.mock('@tanstack/react-query', async (importOriginal) => {
  const actual = await importOriginal<typeof import('@tanstack/react-query')>()
  return {
    ...actual,
    useSuspenseQuery: () => ({ data: { data: users } }),
    useQuery: () => ({ data: [] }),
  }
})

vi.mock('@green-ecolution/module-kit/modules/registry', async () => ({
  moduleManifests: (
    await import('@green-ecolution/module-kit/testing/probeManifest')
  ).probeCapacityModules(),
}))

const { default: TabGeneralData } = await import('./TabGeneralData')

const plan = (userIds: string[]) =>
  planResponse({ status: PlanStatus.Planned, distance: 1000, userIds })
const planning = probePlanning()

const assignedValue = () =>
  screen.getByText('Eingeteilte Mitarbeitende').nextElementSibling?.textContent

describe('TabGeneralData', () => {
  it('lists only the users assigned to the plan', () => {
    render(<TabGeneralData plan={plan(['u1'])} planning={planning} />)

    expect(assignedValue()).toBe('Max Mustermann')
  })

  it('shows a placeholder when nobody is assigned', () => {
    render(<TabGeneralData plan={plan([])} planning={planning} />)

    expect(assignedValue()).toBe('Keine Angabe')
  })

  it('says when only the trailer carries the load', () => {
    const trailerOnly = planResponse({
      trailer: { numberPlate: 'FL-TR 1' } as never,
      transporterCapacityUsed: false,
    })
    render(<TabGeneralData plan={trailerOnly} planning={planning} />)

    expect(screen.getByText('Flüssigkeitstank des Fahrzeugs').nextElementSibling?.textContent).toBe(
      'Bleibt leer, nur der Anhänger führt Flüssigkeit',
    )
  })

  it('words the vehicle row after the capacity kind of the plan module', () => {
    const trailerOnly = planResponse({
      trailer: { numberPlate: 'FL-TR 1' } as never,
      transporterCapacityUsed: false,
    })
    render(<TabGeneralData plan={trailerOnly} planning={probePlanning({ capacityKind: 'bulk' })} />)

    expect(screen.getByText('Schüttgutraum des Fahrzeugs').nextElementSibling?.textContent).toBe(
      'Bleibt leer, nur der Anhänger führt Schüttgut',
    )
  })

  it('leaves out the tank row for a plan without trailer', () => {
    render(<TabGeneralData plan={plan([])} planning={planning} />)

    expect(screen.queryByText('Flüssigkeitstank des Fahrzeugs')).not.toBeInTheDocument()
  })

  it('renders the summary of the plan module and counts its stops in its words', async () => {
    render(
      <TabGeneralData
        plan={planResponse({ stops: ['c1', 'c2'], totalDemand: 160 })}
        planning={planning}
      />,
    )

    expect(await screen.findByTestId('plan-summary')).toBeInTheDocument()
    expect(screen.getByText('Anzahl der Prüfstopps').nextElementSibling?.textContent).toBe(
      '2 Prüfstopps',
    )
    expect(screen.getByText('Flüssigkeitsbedarf').nextElementSibling?.textContent).toBe('160 Liter')
  })

  it('leaves out the capacity rows of a kind no module declares', () => {
    const trailerOnly = planResponse({
      trailer: { numberPlate: 'FL-TR 1' } as never,
      transporterCapacityUsed: false,
      totalDemand: 160,
    })
    render(<TabGeneralData plan={trailerOnly} planning={probePlanning({ capacityKind: 'sand' })} />)

    expect(screen.queryByText(/bedarf$/)).not.toBeInTheDocument()
    expect(screen.queryByText(/des Fahrzeugs$/)).not.toBeInTheDocument()
    expect(screen.getByText('Zusätzlicher Anhänger')).toBeInTheDocument()
  })
})
