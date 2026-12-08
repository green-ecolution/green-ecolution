import { useCallback } from 'react'
import { useNavigate } from '@tanstack/react-router'
import MapBackgroundClick from '@green-ecolution/module-kit/components/map-gl/MapBackgroundClick'
import useClusterBoundaryLayer from '../map-gl/layers/useClusterBoundaryLayer'
import useClusterMarkerLayer from '../map-gl/layers/useClusterMarkerLayer'
import { useIrrigationMapSearch, WATERING_STATUS_PARAM } from '../../lib/mapSearch'

// The trees' point layer: the boundaries lie under the trees, as on every other tree map.
const TREE_POINTS_LAYER = 'gec-tree-points'

const IrrigationMapOverview = () => {
  const navigate = useNavigate({ from: '/map' })
  const search = useIrrigationMapSearch()
  const searchTerm = search.q ?? ''
  const wateringStatuses = search[WATERING_STATUS_PARAM]

  const handleOpenCluster = useCallback(
    (clusterId: string) => {
      navigate({ to: '/map', search: (prev) => ({ ...prev, cluster: clusterId }) }).catch((error) =>
        console.error('Navigation failed:', error),
      )
    },
    [navigate],
  )

  const handleClosePanel = useCallback(() => {
    navigate({ to: '/map', search: (prev) => ({ ...prev, cluster: undefined }) }).catch((error) =>
      console.error('Navigation failed:', error),
    )
  }, [navigate])

  useClusterBoundaryLayer({
    onBoundaryClick: handleOpenCluster,
    selectedClusterId: search.cluster,
    wateringStatuses,
    nameFilter: searchTerm,
    beforeLayerId: TREE_POINTS_LAYER,
  })
  useClusterMarkerLayer({
    onClusterClick: handleOpenCluster,
    wateringStatuses,
    nameFilter: searchTerm,
  })

  return <MapBackgroundClick onBackground={handleClosePanel} />
}

export default IrrigationMapOverview
