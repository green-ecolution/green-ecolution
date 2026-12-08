import { describe, expect, it } from 'vitest'
import { render, screen } from '@testing-library/react'
import { fillState } from '../testing/bins'
import FillStateBadge from './FillStateBadge'

describe('FillStateBadge', () => {
  it('shows a full bin with its percentage', () => {
    render(<FillStateBadge state={fillState('full', 85)} />)
    expect(screen.getByText('Voll · 85 %')).toBeInTheDocument()
  })

  it('shows a normal bin with its percentage', () => {
    render(<FillStateBadge state={fillState('normal', 40)} />)
    expect(screen.getByText('Normal · 40 %')).toBeInTheDocument()
  })

  it('leaves the percentage out for an emptied bin, since the reading predates the emptying', () => {
    render(<FillStateBadge state={fillState('empty', 85)} />)
    expect(screen.getByText('Geleert')).toBeInTheDocument()
    expect(screen.queryByText(/85/)).not.toBeInTheDocument()
  })

  it('shows an unknown state without a percentage', () => {
    render(<FillStateBadge state={fillState('unknown')} />)
    expect(screen.getByText('Unbekannt')).toBeInTheDocument()
  })

  it('shows the state alone when no percentage is known', () => {
    render(<FillStateBadge state={fillState('normal')} />)
    expect(screen.getByText('Normal')).toBeInTheDocument()
  })

  it('colors the badge by state', () => {
    const { rerender } = render(<FillStateBadge state={fillState('full', 85)} />)
    expect(screen.getByText('Voll · 85 %').closest('[data-fill-state]')).toHaveClass('text-red-700')
    rerender(<FillStateBadge state={fillState('normal', 40)} />)
    expect(screen.getByText('Normal · 40 %').closest('[data-fill-state]')).toHaveClass(
      'text-green-dark',
    )
    rerender(<FillStateBadge state={fillState('empty')} />)
    expect(screen.getByText('Geleert').closest('[data-fill-state]')).toHaveClass('text-dark-600')
    rerender(<FillStateBadge state={fillState('unknown')} />)
    expect(screen.getByText('Unbekannt').closest('[data-fill-state]')).toHaveClass('border-dashed')
  })

  it('the_badge_renders_nothing_without_state', () => {
    const { container } = render(<FillStateBadge />)
    expect(container).toBeEmptyDOMElement()
  })

  it('shows a placeholder while the state loads and then the state', () => {
    const { container, rerender } = render(<FillStateBadge loading />)
    expect(container.querySelector('[data-fill-state-loading]')).toBeInTheDocument()
    rerender(<FillStateBadge state={fillState('full', 85)} loading />)
    expect(container.querySelector('[data-fill-state-loading]')).not.toBeInTheDocument()
    expect(screen.getByText('Voll · 85 %')).toBeInTheDocument()
  })
})
