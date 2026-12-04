import { useEffect, useMemo, Suspense } from 'react'
import { useSuspenseQuery } from '@tanstack/react-query'
import { Loading } from '@green-ecolution/ui'
import { useTranslation } from 'react-i18next'
import type { PlanResponse } from '@green-ecolution/backend-client'
import { routingStartPointsQuery, planQueries } from '@green-ecolution/module-kit/api/queries'
import RoutePointMarkers, {
  buildRoutePoints,
  type RoutePointMarkerData,
} from '@green-ecolution/module-kit/components/map-gl/RoutePointMarkers'
import { useMapCenter } from '@green-ecolution/module-kit/components/map-gl/useMapView'
import MapPreview from '@green-ecolution/module-kit/components/map-gl/MapPreview'
import { useMaplibreMap } from '@green-ecolution/module-kit/components/map-gl/MapContext'
import useRouteLayer from '@green-ecolution/module-kit/components/map-gl/layers/useRouteLayer'
import { isMapAlive } from '@green-ecolution/module-kit/components/map-gl/mapReady'
import { planTextKey } from '@green-ecolution/module-kit/modules/planning'
import type { ModulePlanning } from '@green-ecolution/module-kit/modules/types'

interface PlanPreviewRouteProps {
  plan: PlanResponse
  planning: ModulePlanning | undefined
}

const RoutePreviewLayers = ({
  planId,
  startPointName,
}: {
  planId: string
  startPointName?: string | null
}) => {
  const map = useMaplibreMap()
  const { data: route } = useSuspenseQuery(planQueries.route(planId))
  const { data: startPoints } = useSuspenseQuery(routingStartPointsQuery())
  const routePoints = useMemo<RoutePointMarkerData[]>(
    () => buildRoutePoints(startPoints, startPointName, route?.stationVisits),
    [startPoints, startPointName, route],
  )

  const routeCoordinates = route?.geometry.coordinates as [number, number][] | undefined

  useRouteLayer({ coordinates: routeCoordinates })

  useEffect(() => {
    if (!isMapAlive(map) || !routeCoordinates?.length) return
    let [minLng, minLat] = routeCoordinates[0]
    let [maxLng, maxLat] = routeCoordinates[0]
    for (const [lng, lat] of routeCoordinates) {
      if (lng < minLng) minLng = lng
      if (lng > maxLng) maxLng = lng
      if (lat < minLat) minLat = lat
      if (lat > maxLat) maxLat = lat
    }
    map.fitBounds(
      [
        [minLng, minLat],
        [maxLng, maxLat],
      ],
      { padding: 64, maxZoom: 16 },
    )
  }, [map, routeCoordinates])

  return <RoutePointMarkers points={routePoints} />
}

/** The core draws the route and its stations; the plan module draws its stops on top. */
const PlanPreviewRoute = ({ plan: plan, planning }: PlanPreviewRouteProps) => {
  const { t, i18n } = useTranslation('plan')
  const [centerLat, centerLng] = useMapCenter()

  return (
    <MapPreview
      center={[centerLng, centerLat]}
      zoom={13}
      interactive
      className="h-[40rem]"
      ariaLabel={i18n.t(
        planTextKey(planning, 'routePreviewAriaLabel', 'plan:detail.routePreviewAriaLabel'),
      )}
    >
      <Suspense
        fallback={
          <Loading className="justify-center" label={t('detail.routePreviewLoadingLabel')} />
        }
      >
        <RoutePreviewLayers planId={plan.id} startPointName={plan.startPointName} />
        {planning && <planning.RouteOverlay plan={plan} />}
      </Suspense>
    </MapPreview>
  )
}

export default PlanPreviewRoute
