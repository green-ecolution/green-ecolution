import { describe, expect, it, vi } from 'vitest'
import { screen } from '@testing-library/react'
import { WateringStatus } from '@green-ecolution/backend-client'
import { renderInRouter } from '@green-ecolution/module-kit/testing/router'

vi.mock('../../api/queries', async () => {
  const actual = await vi.importActual<typeof import('../../api/queries')>('../../api/queries')
  return {
    ...actual,
    clusterQueries: {
      ...actual.clusterQueries,
      detail: (id: string) => ({
        queryKey: ['tree-watering-section-test', id],
        queryFn: () =>
          Promise.resolve({
            id,
            name: 'Hafenspitze',
            wateringStatus: WateringStatus.Moderate,
            trees: [{ id: 't1' }, { id: 't2' }, { id: 't3' }],
            region: { id: 1, name: 'Mürwik' },
          }),
      }),
    },
  }
})

const { default: TreeWateringSection } = await import('./TreeWateringSection')

describe('TreeWateringSection', () => {
  it('shows the watering status and the last watering of the tree', async () => {
    renderInRouter(
      <TreeWateringSection
        id="t1"
        state={{ wateringStatus: WateringStatus.Bad, lastWatered: '2026-06-01T08:00:00Z' }}
      />,
    )

    expect(await screen.findByText('Bewässerungszustand')).toBeInTheDocument()
    expect(screen.getByText('Sehr trocken')).toBeInTheDocument()
    expect(screen.getByText('01.06.2026')).toBeInTheDocument()
  })

  it('links the group of the tree and notes a status that deviates from it', async () => {
    renderInRouter(
      <TreeWateringSection
        id="t1"
        state={{ wateringStatus: WateringStatus.Bad, clusterId: 'c1', clusterName: 'Hafenspitze' }}
      />,
    )

    const link = await screen.findByRole('link', { name: /Hafenspitze/ })
    expect(link).toHaveAttribute('href', '/irrigation/clusters/c1')
    expect(await screen.findByText('Leicht trocken · 3 Bäume · Mürwik')).toBeInTheDocument()
    expect(screen.getByText(/Dieser Baum ist als »Sehr trocken« bewertet/)).toBeInTheDocument()
  })

  it('explains what a tree without group lacks', async () => {
    renderInRouter(
      <TreeWateringSection id="t1" state={{ wateringStatus: WateringStatus.Unknown }} />,
    )

    expect(
      await screen.findByText(/Dieser Baum ist keiner Bewässerungsgruppe zugeordnet/),
    ).toBeInTheDocument()
  })

  it('shows nothing for a tree the task has no state for', async () => {
    renderInRouter(
      <>
        <span>page</span>
        <TreeWateringSection id="t1" />
      </>,
    )

    await screen.findByText('page')
    expect(screen.queryByText('Bewässerungszustand')).not.toBeInTheDocument()
  })
})
