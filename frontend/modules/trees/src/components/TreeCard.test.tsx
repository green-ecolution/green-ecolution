import { beforeEach, describe, expect, it, vi } from 'vitest'
import { screen } from '@testing-library/react'
import { renderInRouter } from '@green-ecolution/module-kit/testing/router'
import type { ContributedStates } from '@green-ecolution/module-kit/components/general/objects/useContributedStates'
import { activateModules } from '../testing/probeTask'
import { TREE_FIRST_ID, treeFixtures } from '../testing/trees'

vi.stubEnv('VITE_AUTH_BYPASS', 'true')

vi.mock('@green-ecolution/module-kit/modules/registry', async () => {
  const { probeTreeTask } = await import('../testing/probeTask')
  return {
    sortManifests: (manifests: unknown[]) => manifests,
    moduleManifests: [probeTreeTask()],
  }
})

const { default: TreeCard } = await import('./TreeCard')

const noStates: ContributedStates = new Map()

describe('TreeCard', () => {
  beforeEach(() => {
    activateModules()
  })

  it('links to the tree and shows number, species and planting year', async () => {
    renderInRouter(<TreeCard tree={treeFixtures[0]} states={noStates} />)

    const link = await screen.findByRole('link')
    expect(link).toHaveAttribute('href', `/trees/${TREE_FIRST_ID}`)
    expect(link).toHaveTextContent('T-0042')
    expect(link).toHaveTextContent('Quercus robur')
    expect(link).toHaveTextContent('2012')
    expect(link).toHaveTextContent('kein Sensor')
  })

  it('shows no watering state, group or last watering without a task', async () => {
    renderInRouter(<TreeCard tree={treeFixtures[0]} states={noStates} />)

    await screen.findByRole('link')
    expect(screen.queryByText(/Bewässerungsgruppe|Gegossen|Unbekannt/)).not.toBeInTheDocument()
    expect(screen.queryByText(/^chore:/)).not.toBeInTheDocument()
  })

  it('shows the badge and the list line of an active task', async () => {
    activateModules('chore')
    const states: ContributedStates = new Map([['chore', { [TREE_FIRST_ID]: { status: 'late' } }]])

    renderInRouter(<TreeCard tree={treeFixtures[0]} states={states} />)

    expect(await screen.findByText('chore:late')).toBeInTheDocument()
    expect(screen.getByText('chore-line:late')).toBeInTheDocument()
  })
})
