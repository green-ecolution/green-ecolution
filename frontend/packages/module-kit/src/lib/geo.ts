import type { LngLatBoundsLike } from 'maplibre-gl'

const EARTH_RADIUS_METERS = 6_371_000

export interface GeoPoint {
  latitude: number
  longitude: number
}

const radians = (degrees: number) => (degrees * Math.PI) / 180

export const distanceMeters = (a: GeoPoint, b: GeoPoint): number => {
  const dLat = radians(b.latitude - a.latitude)
  const dLng = radians(b.longitude - a.longitude)
  const h =
    Math.sin(dLat / 2) ** 2 +
    Math.cos(radians(a.latitude)) * Math.cos(radians(b.latitude)) * Math.sin(dLng / 2) ** 2
  return 2 * EARTH_RADIUS_METERS * Math.asin(Math.sqrt(h))
}

export const boundsOf = (points: readonly GeoPoint[]): LngLatBoundsLike | undefined => {
  if (points.length === 0) return undefined
  const lngs = points.map(({ longitude }) => longitude)
  const lats = points.map(({ latitude }) => latitude)
  return [
    [Math.min(...lngs), Math.min(...lats)],
    [Math.max(...lngs), Math.max(...lats)],
  ]
}
