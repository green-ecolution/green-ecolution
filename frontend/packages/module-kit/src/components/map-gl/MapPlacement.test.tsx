import { beforeEach, describe, expect, it, vi } from 'vitest'
import { act, render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import type { MapClickLngLat } from './useMapClick'

const mapClick: { current?: (pos: MapClickLngLat) => void } = {}

vi.mock('./useMapClick', () => ({
  useMapClick: (onClick: (pos: MapClickLngLat) => void) => {
    mapClick.current = onClick
  },
}))
vi.mock('./DraggableMarker', () => ({
  default: ({
    lat,
    lng,
    onDragEnd,
  }: {
    lat: number
    lng: number
    onDragEnd?: (pos: { lat: number; lng: number }) => void
  }) => (
    <button type="button" onClick={() => onDragEnd?.({ lat: 54.8, lng: 9.45 })}>
      {`marker ${lat} ${lng}`}
    </button>
  ),
}))

const { default: MapPlacement } = await import('./MapPlacement')

describe('MapPlacement', () => {
  const onChange = vi.fn()

  beforeEach(() => {
    onChange.mockClear()
    mapClick.current = undefined
  })

  it('places with the first click', () => {
    render(<MapPlacement onChange={onChange} />)
    expect(screen.queryByRole('button', { name: /marker/ })).not.toBeInTheDocument()
    act(() => mapClick.current?.({ lat: 54.78, lng: 9.43 }))
    expect(onChange).toHaveBeenCalledWith({ lat: 54.78, lng: 9.43 })
  })

  it('ignores clicks once placed', () => {
    render(<MapPlacement position={{ lat: 54.78, lng: 9.43 }} onChange={onChange} />)
    act(() => mapClick.current?.({ lat: 1, lng: 2 }))
    expect(onChange).not.toHaveBeenCalled()
  })

  it('moves by dragging', async () => {
    const user = userEvent.setup()
    render(<MapPlacement position={{ lat: 54.78, lng: 9.43 }} onChange={onChange} />)
    await user.click(screen.getByRole('button', { name: 'marker 54.78 9.43' }))
    expect(onChange).toHaveBeenCalledWith({ lat: 54.8, lng: 9.45 })
  })
})
