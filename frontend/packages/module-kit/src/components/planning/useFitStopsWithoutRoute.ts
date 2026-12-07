import { useEffect } from 'react'
import { useSuspenseQuery } from '@tanstack/react-query'
import { planQueries } from '../../api/queries'
import { boundsOf, type GeoPoint } from '../../lib/geo'
import { useMaplibreMap } from '../map-gl/MapContext'
import { isMapAlive } from '../map-gl/mapReady'

/** The core frames the map on the route; a plan without one is framed on its stops. */
const useFitStopsWithoutRoute = (planId: string, points: readonly GeoPoint[]) => {
  const map = useMaplibreMap()
  const { data: route } = useSuspenseQuery(planQueries.route(planId))
  const hasRoute = Boolean(route?.geometry.coordinates.length)

  useEffect(() => {
    if (hasRoute || !isMapAlive(map)) return
    const bounds = boundsOf(points)
    if (bounds) map.fitBounds(bounds, { padding: 64, maxZoom: 16 })
  }, [map, hasRoute, points])
}

export default useFitStopsWithoutRoute
