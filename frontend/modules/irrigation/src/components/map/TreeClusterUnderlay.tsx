import { useLocation } from '@tanstack/react-router'
import { useHasPermission } from '@green-ecolution/module-kit/lib/auth/useHasPermission'
import type { ContributedMapLayerProps } from '@green-ecolution/module-kit/modules/types'
import useClusterBoundaryLayer from '../map-gl/layers/useClusterBoundaryLayer'

const Boundaries = ({ beforeId }: Pick<ContributedMapLayerProps, 'beforeId'>) => {
  useClusterBoundaryLayer({ interactive: false, beforeLayerId: beforeId })
  return null
}

const isMapOverview = (pathname: string) => pathname === '/map' || pathname === '/map/'

/**
 * The group boundaries under the trees of every tree map. The map overview draws its own
 * clickable boundaries on the same layers, so the underlay stays away from it.
 */
const TreeClusterUnderlay = ({ beforeId }: ContributedMapLayerProps) => {
  const pathname = useLocation({ select: (location) => location.pathname })
  // The boundaries load suspending; a refused request would take the tree map down with it.
  const canReadClusters = useHasPermission(['tree_cluster:read'])
  if (!canReadClusters || isMapOverview(pathname)) return null
  return <Boundaries beforeId={beforeId} />
}

export default TreeClusterUnderlay
