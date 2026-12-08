import { beforeEach, describe, expect, it, vi } from 'vitest'
import { screen } from '@testing-library/react'
import type { SensorResponse } from '@green-ecolution/backend-client'
import { renderInRouter } from '@green-ecolution/module-kit/testing/router'
import { activateModules, answerChoreStates } from '../../testing/probeTask'
import { TREE_FIRST_ID, treeFixtures } from '../../testing/trees'

vi.stubEnv('VITE_AUTH_BYPASS', 'true')

vi.mock('@green-ecolution/module-kit/modules/registry', async () => {
  const { probeTreeTask } = await import('../../testing/probeTask')
  return {
    sortManifests: (manifests: unknown[]) => manifests,
    moduleManifests: [probeTreeTask()],
  }
})

// MapLibre needs a WebGL context, which jsdom does not provide.
vi.mock('@green-ecolution/module-kit/components/map-gl/MapPreview', () => ({
  default: () => <div data-testid="map-preview" />,
}))

const { default: TreePlacement } = await import('./TreePlacement')
const { treeApi } = await import('../../api/client')

const sensor = {
  id: 'eui-test',
  location: { latitude: 54.78, longitude: 9.43 },
  target: { module: 'trees', kind: 'tree', id: TREE_FIRST_ID },
  targetLabel: 'T-0042',
} as unknown as SensorResponse

describe('TreePlacement', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
    vi.spyOn(treeApi, 'getTree').mockResolvedValue(treeFixtures[0])
    activateModules()
  })

  it('names the tree the sensor sits on and links to it', async () => {
    renderInRouter(<TreePlacement sensor={sensor} />)

    const link = await screen.findByRole('link')
    expect(link).toHaveAttribute('href', `/trees/${TREE_FIRST_ID}`)
    expect(link).toHaveTextContent('Baum-Nr. T-0042')
    expect(link).toHaveTextContent('Quercus robur')
    expect(screen.getByTestId('map-preview')).toBeInTheDocument()
  })

  it('shows no watering group without a task', async () => {
    renderInRouter(<TreePlacement sensor={sensor} />)

    await screen.findByRole('link')
    expect(screen.getAllByRole('link')).toHaveLength(1)
    expect(screen.queryByText(/Bewässerungsgruppe/)).not.toBeInTheDocument()
    expect(screen.queryByText(/^chore:/)).not.toBeInTheDocument()
  })

  it('shows the sensor line of an active task', async () => {
    activateModules('chore')
    answerChoreStates((ids) => Object.fromEntries(ids.map((id) => [id, { status: 'late' }])))

    renderInRouter(<TreePlacement sensor={sensor} />)

    expect(await screen.findByText('chore:late')).toBeInTheDocument()
  })

  it('says so when the tree cannot be loaded', async () => {
    vi.spyOn(treeApi, 'getTree').mockRejectedValue(new Error('boom'))
    renderInRouter(<TreePlacement sensor={sensor} />)

    expect(await screen.findByText('Baum nicht geladen')).toBeInTheDocument()
  })
})
