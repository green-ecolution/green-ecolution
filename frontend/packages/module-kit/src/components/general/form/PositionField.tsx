import { useState } from 'react'
import { MapPin } from 'lucide-react'
import MapPlacement, { type LngLat } from '../../map-gl/MapPlacement'
import MapPreview from '../../map-gl/MapPreview'

interface PositionFieldProps {
  lat?: number
  lng?: number
  onChange: (position: LngLat) => void
  label: string
  hint: string
  moveHint: string
  mapAriaLabel: string
  error?: string
}

const PositionField = ({
  lat,
  lng,
  onChange,
  label,
  hint,
  moveHint,
  mapAriaLabel,
  error,
}: PositionFieldProps) => {
  const position = lat != null && lng != null ? { lat, lng } : undefined
  // Framed once: following every drag would pull the map from under the cursor.
  const [initialCenter] = useState<[number, number] | undefined>(() =>
    position ? [position.lng, position.lat] : undefined,
  )

  return (
    <div className="flex flex-col gap-2">
      <span className="text-sm font-medium">{label}</span>
      <MapPreview
        interactive
        center={initialCenter}
        zoom={initialCenter ? 17 : 13}
        ariaLabel={mapAriaLabel}
        className="h-72"
      >
        <MapPlacement position={position} onChange={onChange} />
      </MapPreview>
      {position && (
        <p className="flex items-center gap-2 text-sm tabular-nums text-dark-600">
          <MapPin aria-hidden className="size-4 text-primary-500" />
          {position.lat.toFixed(5)}, {position.lng.toFixed(5)}
        </p>
      )}
      {error ? (
        <p role="alert" className="text-sm text-destructive">
          {error}
        </p>
      ) : (
        <p className="text-sm text-dark-600">{position ? moveHint : hint}</p>
      )}
    </div>
  )
}

export default PositionField
