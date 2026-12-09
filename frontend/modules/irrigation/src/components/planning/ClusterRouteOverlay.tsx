import { Suspense, useCallback, useMemo, useState } from 'react'
import { useSuspenseQuery } from '@tanstack/react-query'
import { useNavigate } from '@tanstack/react-router'
import type { PlanResponse } from '@green-ecolution/backend-client'
import { LAYERS as CORE_LAYERS } from '@green-ecolution/module-kit/components/map-gl/mapStyle'
import useFitStopsWithoutRoute from '@green-ecolution/module-kit/components/planning/useFitStopsWithoutRoute'
import { clusterQueries } from '../../api/queries'
import useClusterBoundaryLayer from '../map-gl/layers/useClusterBoundaryLayer'
import useClusterMarkerLayer from '../map-gl/layers/useClusterMarkerLayer'
import ClusterPanel from '../map/cluster-panel/ClusterPanel'

const ClusterRouteOverlay = ({ plan }: { plan: PlanResponse }) => {
  const [selectedClusterId, setSelectedClusterId] = useState<string | null>(null)
  const navigate = useNavigate()
  const { data: markers } = useSuspenseQuery(clusterQueries.markers())
  const stopMarkers = useMemo(() => {
    const ids = new Set(plan.stops)
    return markers.data.filter((marker) => ids.has(marker.id))
  }, [markers, plan.stops])

  const handleSelectCluster = useCallback((id: string) => setSelectedClusterId(id), [])

  // Boundaries stay below the route, markers above it.
  useClusterBoundaryLayer({
    onBoundaryClick: handleSelectCluster,
    clusterIds: plan.stops,
    beforeLayerId: CORE_LAYERS.routeCasing,
  })
  useClusterMarkerLayer({
    onClusterClick: handleSelectCluster,
    clusterIds: plan.stops,
    flyToOnClick: false,
  })
  useFitStopsWithoutRoute(plan.id, stopMarkers)

  if (!selectedClusterId) return null

  const goTo = (
    to: '/irrigation/clusters/$clusterId' | '/map/irrigation/clusters/$clusterId/edit',
  ) =>
    navigate({ to, params: { clusterId: selectedClusterId } }).catch((error) =>
      console.error('Navigation failed:', error),
    )

  return (
    <Suspense fallback={null}>
      <ClusterPanel
        key={selectedClusterId}
        clusterId={selectedClusterId}
        onClose={() => setSelectedClusterId(null)}
        onOpenDashboard={() => void goTo('/irrigation/clusters/$clusterId')}
        onEdit={() => void goTo('/map/irrigation/clusters/$clusterId/edit')}
      />
    </Suspense>
  )
}

export default ClusterRouteOverlay
