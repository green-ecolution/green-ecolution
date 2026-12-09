import { useMemo } from 'react'
import { useQuery } from '@tanstack/react-query'
import useViewportBBox from '@green-ecolution/module-kit/components/map-gl/hooks/useViewportBBox'
import { useMapZoom } from '@green-ecolution/module-kit/components/map-gl/useMapView'
import ContributedMapLayers from '@green-ecolution/module-kit/components/general/objects/ContributedMapLayers'
import { formatBBox, treeQueries } from '../../../api/queries'
import { TREE_ZOOM_THRESHOLD } from '../../../lib/mapStyle'
import { treeObject } from '../../../lib/targets'
import useTreeMarkerLayer, { type TreeMarkerPoint } from './useTreeMarkerLayer'

export const CONTEXT_TREES_LAYER = 'gec-context-trees'

/** The neighbouring trees and the task layers as unclickable context while a tree is placed or moved. */
const ContextTreeLayers = () => {
  const viewport = useViewportBBox()
  // Only the detailed zoom levels show individual trees, so skip the fetch below it.
  const showsTrees = useMapZoom() >= TREE_ZOOM_THRESHOLD
  const { data } = useQuery({
    ...treeQueries.markers({ bbox: viewport }),
    enabled: showsTrees,
  })
  const trees = useMemo<TreeMarkerPoint[]>(
    () =>
      showsTrees
        ? (data?.data ?? []).map(({ id, longitude, latitude }) => ({ id, longitude, latitude }))
        : [],
    [showsTrees, data],
  )

  useTreeMarkerLayer({
    trees,
    id: CONTEXT_TREES_LAYER,
    minZoom: TREE_ZOOM_THRESHOLD,
    interactive: false,
  })

  return (
    <ContributedMapLayers
      object={treeObject}
      bbox={formatBBox(viewport)}
      ids={trees.map(({ id }) => id)}
      beforeId={CONTEXT_TREES_LAYER}
    />
  )
}

export default ContextTreeLayers
