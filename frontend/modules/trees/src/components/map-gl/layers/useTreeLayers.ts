import { useMemo } from 'react'
import { useQuery } from '@tanstack/react-query'
import useViewportBBox from '@green-ecolution/module-kit/components/map-gl/hooks/useViewportBBox'
import { useMapZoom } from '@green-ecolution/module-kit/components/map-gl/useMapView'
import { treeQueries } from '../../../api/queries'
import { TREE_ZOOM_THRESHOLD } from '../../../lib/mapStyle'
import useTreeMarkerLayer, { type TreeMarkerPoint } from './useTreeMarkerLayer'

export const CONTEXT_TREES_LAYER = 'gec-context-trees'

/** The neighbouring trees as plain, unclickable context while a tree is placed or moved. */
const useTreeLayers = () => {
  const bbox = useViewportBBox()
  const zoom = useMapZoom()
  // Only the detailed zoom levels show individual trees, so skip the fetch below it.
  const { data } = useQuery({
    ...treeQueries.markers({ bbox }),
    enabled: zoom >= TREE_ZOOM_THRESHOLD,
  })
  const trees = useMemo<TreeMarkerPoint[]>(
    () => (data?.data ?? []).map(({ id, longitude, latitude }) => ({ id, longitude, latitude })),
    [data],
  )

  useTreeMarkerLayer({
    trees,
    id: CONTEXT_TREES_LAYER,
    minZoom: TREE_ZOOM_THRESHOLD,
    interactive: false,
  })
}

export default useTreeLayers
