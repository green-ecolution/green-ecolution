import { beforeEach, describe, expect, it, vi } from 'vitest'
import { screen, waitFor } from '@testing-library/react'
import type { BinResponse } from '@green-ecolution/backend-client'
import { renderInRouter } from '@green-ecolution/module-kit/testing/router'
import { binFixtures } from '../../testing/bins'
import { activateModules, answerChoreStates } from '../../testing/probeTask'
import BinPickList from './BinPickList'

vi.stubEnv('VITE_AUTH_BYPASS', 'true')

vi.mock('@green-ecolution/module-kit/lib/auth/session', () => ({
  getAuthSession: () => ({ getAccessToken: () => Promise.resolve(null) }),
}))
vi.mock('@green-ecolution/module-kit/modules/registry', async () => {
  const { probeBinTask } = await import('../../testing/probeTask')
  return {
    sortManifests: (manifests: unknown[]) => manifests,
    moduleManifests: [probeBinTask()],
  }
})

const manyBins = (count: number): BinResponse[] =>
  Array.from({ length: count }, (_, index) => ({
    ...binFixtures[1],
    id: `bin-${index}`,
    number: `N-${index}`,
  }))

const renderList = (bins: BinResponse[]) =>
  renderInRouter(
    <BinPickList
      bins={bins}
      loading={false}
      failed={false}
      onRetry={vi.fn()}
      selectedId={null}
      onSelect={vi.fn()}
    />,
  )

describe('BinPickList', () => {
  beforeEach(() => {
    activateModules('chore')
  })

  it('splits_more_than_1000_bins_into_requests_of_1000_and_every_bin_gets_its_line', async () => {
    const requests = answerChoreStates((ids) =>
      Object.fromEntries(ids.map((id) => [id, { status: 'late' }])),
    )
    renderList(manyBins(1001))

    await waitFor(() => expect(requests).toHaveLength(2))
    expect(requests.map((ids) => ids.length).sort((a, b) => a - b)).toEqual([1, 1000])
    await waitFor(() => expect(screen.getAllByText('chore:late')).toHaveLength(1001))
  })

  it('shows no line of a task that is not active', async () => {
    activateModules()
    const requests = answerChoreStates(() => ({}))
    renderList(manyBins(3))

    expect(await screen.findByText('N-0')).toBeInTheDocument()
    expect(screen.queryByText(/chore:/)).not.toBeInTheDocument()
    expect(requests).toEqual([])
  })
})
