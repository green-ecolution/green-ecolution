import { describe, expect, it } from 'vitest'
import { render, screen } from '@testing-library/react'
import { WateringStatus } from '@green-ecolution/backend-client'
import WateringStatusBadge from './WateringStatusBadge'

describe('WateringStatusBadge', () => {
  it('names the watering status of the tree', () => {
    render(<WateringStatusBadge state={{ wateringStatus: WateringStatus.Bad }} />)

    expect(screen.getByText('Sehr trocken')).toBeInTheDocument()
  })

  it('the_badge_renders_nothing_without_state', () => {
    const { container } = render(<WateringStatusBadge />)

    expect(container).toBeEmptyDOMElement()
  })

  it('holds the place of the badge while the state loads', () => {
    const { container } = render(<WateringStatusBadge loading />)

    expect(container.querySelector('[data-watering-status-loading]')).toBeInTheDocument()
  })
})
