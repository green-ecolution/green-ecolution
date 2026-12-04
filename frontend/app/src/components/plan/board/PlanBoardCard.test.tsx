import { describe, it, expect, vi } from 'vitest'
import { render, screen } from '@testing-library/react'
import type { ReactNode } from 'react'
import { probePlanning } from '@green-ecolution/module-kit/testing/planningManifest'
import { planInList } from '@green-ecolution/module-kit/testing/plans'

vi.mock('@tanstack/react-router', () => ({
  Link: ({ children }: { children: ReactNode }) => <a>{children}</a>,
}))

vi.mock('@green-ecolution/module-kit/modules/registry', async () => ({
  moduleManifests: (
    await import('@green-ecolution/module-kit/testing/probeManifest')
  ).probeCapacityModules(),
}))

const { default: PlanBoardCard } = await import('./PlanBoardCard')

describe('PlanBoardCard', () => {
  it('counts the stops with the module wording and shows the demand in its capacity', () => {
    const plan = planInList({ stops: ['c1', 'c2', 'c3'], totalDemand: 4200 })
    render(
      <PlanBoardCard plan={plan} planning={probePlanning({ capacityKind: 'liquid' })} users={[]} />,
    )

    expect(screen.getByText('3 Prüfstopps')).toBeInTheDocument()
    expect(screen.getByTitle('Flüssigkeitsbedarf')).toHaveTextContent('4.200 Liter')
  })

  it('names the demand after the capacity kind of the module', () => {
    render(
      <PlanBoardCard
        plan={planInList({ totalDemand: 900 })}
        planning={probePlanning({ capacityKind: 'bulk' })}
        users={[]}
      />,
    )

    expect(screen.getByTitle('Schüttgutbedarf')).toHaveTextContent('900 Liter')
  })
})
