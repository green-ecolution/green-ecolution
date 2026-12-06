import { useEffect, useRef } from 'react'
import DraggableMarker from './DraggableMarker'
import { useMapClick } from './useMapClick'

export interface LngLat {
  lat: number
  lng: number
}

interface MapPlacementProps {
  position?: LngLat
  onChange: (position: LngLat) => void
}

// Only the first click places the object; afterwards it moves by dragging the
// marker, so a stray click while panning the map cannot relocate it.
const MapPlacement = ({ position, onChange }: MapPlacementProps) => {
  // Set synchronously so a second click before the parent re-renders cannot place again.
  const placed = useRef(position !== undefined)
  useEffect(() => {
    placed.current = position !== undefined
  }, [position])

  useMapClick((clicked) => {
    if (placed.current) return
    placed.current = true
    onChange(clicked)
  })

  return position ? (
    <DraggableMarker lat={position.lat} lng={position.lng} onDragEnd={onChange} />
  ) : null
}

export default MapPlacement
