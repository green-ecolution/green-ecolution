import type { ReactNode } from 'react'
import { describe, expect, it, vi } from 'vitest'
import { render, screen } from '@testing-library/react'

const centers: ([number, number] | undefined)[] = []

// MapLibre needs WebGL, which jsdom does not provide.
vi.mock('../../map-gl/MapPreview', () => ({
  default: ({
    children,
    ariaLabel,
    center,
  }: {
    children?: ReactNode
    ariaLabel?: string
    center?: [number, number]
  }) => {
    centers.push(center)
    return (
      <div data-testid="map-preview" aria-label={ariaLabel}>
        {children}
      </div>
    )
  },
}))
vi.mock('../../map-gl/MapPlacement', () => ({ default: () => null }))

const { default: PositionField } = await import('./PositionField')

const texts = {
  label: 'Standort',
  hint: 'Klicke auf die Karte',
  moveHint: 'Verschiebe den Marker',
  mapAriaLabel: 'Karte',
}

describe('PositionField', () => {
  it('shows the hint without a position', () => {
    render(<PositionField {...texts} onChange={vi.fn()} />)
    expect(screen.getByText('Standort')).toBeInTheDocument()
    expect(screen.getByText('Klicke auf die Karte')).toBeInTheDocument()
    expect(screen.queryByText(/\d\.\d{5}/)).not.toBeInTheDocument()
  })

  it('shows coordinates and the move hint with one', () => {
    render(<PositionField {...texts} lat={54.78} lng={9.43} onChange={vi.fn()} />)
    expect(screen.getByText('54.78000, 9.43000')).toBeInTheDocument()
    expect(screen.getByText('Verschiebe den Marker')).toBeInTheDocument()
    expect(screen.queryByText('Klicke auf die Karte')).not.toBeInTheDocument()
  })

  it('shows the error instead of the hint', () => {
    render(<PositionField {...texts} onChange={vi.fn()} error="Bitte Standort wählen" />)
    expect(screen.getByRole('alert')).toHaveTextContent('Bitte Standort wählen')
    expect(screen.queryByText('Klicke auf die Karte')).not.toBeInTheDocument()
  })

  it('keeps the initial centre while the position changes', () => {
    centers.length = 0
    const { rerender } = render(
      <PositionField {...texts} lat={54.78} lng={9.43} onChange={vi.fn()} />,
    )
    rerender(<PositionField {...texts} lat={54.8} lng={9.45} onChange={vi.fn()} />)
    expect(centers[centers.length - 1]).toEqual([9.43, 54.78])
  })
})
