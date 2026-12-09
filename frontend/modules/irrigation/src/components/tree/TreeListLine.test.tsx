import { describe, expect, it } from 'vitest'
import { render, screen } from '@testing-library/react'
import { WateringStatus } from '@green-ecolution/backend-client'
import TreeListLine from './TreeListLine'

describe('TreeListLine', () => {
  it('names the group and the last watering of the tree', () => {
    render(
      <TreeListLine
        state={{
          wateringStatus: WateringStatus.Good,
          clusterId: 'c1',
          clusterName: 'Hafenspitze',
          lastWatered: '2026-06-03T08:00:00Z',
        }}
      />,
    )

    expect(screen.getByText('Hafenspitze')).toBeInTheDocument()
    expect(screen.getByText('03.06.2026')).toBeInTheDocument()
    expect(screen.queryByRole('link')).not.toBeInTheDocument()
  })

  it('says so when the tree is in no group and was never watered', () => {
    render(<TreeListLine state={{ wateringStatus: WateringStatus.Unknown }} />)

    expect(screen.getByText('keine Gruppe')).toBeInTheDocument()
    expect(screen.getByText('noch nie gegossen')).toBeInTheDocument()
  })

  it('shows a placeholder while the state loads and nothing after a failure', () => {
    const { container, rerender } = render(<TreeListLine loading />)
    expect(container).not.toBeEmptyDOMElement()

    rerender(<TreeListLine />)
    expect(container).toBeEmptyDOMElement()
  })
})
