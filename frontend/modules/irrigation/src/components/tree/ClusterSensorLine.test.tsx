import { describe, expect, it } from 'vitest'
import { render, screen } from '@testing-library/react'
import { WateringStatus } from '@green-ecolution/backend-client'
import ClusterSensorLine, { ClusterPickerLine } from './ClusterSensorLine'

describe('ClusterSensorLine', () => {
  it('names the group of the tree the sensor sits at', () => {
    render(
      <ClusterSensorLine
        state={{ wateringStatus: WateringStatus.Good, clusterId: 'c1', clusterName: 'Hafenspitze' }}
      />,
    )

    expect(screen.getByText('Hafenspitze')).toBeInTheDocument()
    expect(screen.queryByRole('link')).not.toBeInTheDocument()
  })

  it('says so when the tree is in no group', () => {
    render(<ClusterSensorLine state={{ wateringStatus: WateringStatus.Unknown }} />)

    expect(screen.getByText('keine Gruppe')).toBeInTheDocument()
  })

  it('renders nothing without state', () => {
    const { container } = render(<ClusterSensorLine />)

    expect(container).toBeEmptyDOMElement()
  })

  it('names the group in the tree picker', () => {
    render(
      <ClusterPickerLine
        state={{ wateringStatus: WateringStatus.Good, clusterId: 'c1', clusterName: 'Hafenspitze' }}
      />,
    )

    expect(screen.getByText('Hafenspitze')).toBeInTheDocument()
  })
})
