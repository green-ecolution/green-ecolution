import { useEffect } from 'react'
import { useSuspenseQuery } from '@tanstack/react-query'
import type { LngLatBoundsLike } from 'maplibre-gl'
import type { ClusterMarkerResponse } from '@green-ecolution/backend-client'
import { planQueries } from '@green-ecolution/module-kit/api/queries'
import { useMaplibreMap } from '@green-ecolution/module-kit/components/map-gl/MapContext'
import { boundsOf } from '@green-ecolution/module-kit/lib/geo'
import { isMapAlive } from '@green-ecolution/module-kit/components/map-gl/mapReady'
import { clusterQueries } from '../../api/queries'

export const stopBounds = (
  markers: ClusterMarkerResponse[],
  stopIds: string[],
): LngLatBoundsLike | undefined => {
  const ids = new Set(stopIds)
  return boundsOf(markers.filter((m) => ids.has(m.id)))
}

/** The core frames the map on the route; a plan without one is framed on its clusters. */
const useFitStopsWithoutRoute = (planId: string, stopIds: string[]) => {
  const map = useMaplibreMap()
  const { data: route } = useSuspenseQuery(planQueries.route(planId))
  const { data: markers } = useSuspenseQuery(clusterQueries.markers())
  const hasRoute = Boolean(route?.geometry.coordinates.length)

  useEffect(() => {
    if (hasRoute || !isMapAlive(map)) return
    const bounds = stopBounds(markers.data, stopIds)
    if (bounds) map.fitBounds(bounds, { padding: 64, maxZoom: 16 })
  }, [map, hasRoute, markers, stopIds])
}

export default useFitStopsWithoutRoute
