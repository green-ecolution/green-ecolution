import { useCallback, useMemo } from 'react'
import type { ExpressionSpecification } from 'maplibre-gl'
import { useNavigate } from '@tanstack/react-router'
import { useQuery } from '@tanstack/react-query'
import MapBackgroundClick from '@green-ecolution/module-kit/components/map-gl/MapBackgroundClick'
import useViewportBBox from '@green-ecolution/module-kit/components/map-gl/hooks/useViewportBBox'
import { usePointLayer } from '@green-ecolution/module-kit/components/map-gl/layers/usePointLayer'
import { useMapZoom } from '@green-ecolution/module-kit/components/map-gl/useMapView'
import { useContributedColoring } from '@green-ecolution/module-kit/components/map-gl/objects/useContributedColoring'
import ContributedMapLayers from '@green-ecolution/module-kit/components/general/objects/ContributedMapLayers'
import { useContributedMapFilters } from '@green-ecolution/module-kit/components/general/objects/useContributedMapFilters'
import { formatBBox, treeQueries } from '../../api/queries'
import { useTreesMapSearch } from '../../lib/mapSearch'
import {
  LAYERS,
  neutralColoring,
  TREE_ICON,
  TREE_ZOOM_THRESHOLD,
  treePoints,
} from '../../lib/mapStyle'
import { treeObject } from '../../lib/targets'

const TREE_RADIUS: ExpressionSpecification = [
  'interpolate',
  ['linear'],
  ['zoom'],
  17,
  9,
  19,
  14,
  22,
  18,
]

const TREE_ICON_LAYOUT = {
  image: TREE_ICON,
  size: [
    'interpolate',
    ['linear'],
    ['zoom'],
    17,
    0.46,
    19,
    0.72,
    22,
    0.95,
  ] satisfies ExpressionSpecification,
}

const TreesMapOverview = () => {
  const navigate = useNavigate({ from: '/map' })
  const { tree: selectedId } = useTreesMapSearch()
  const viewport = useViewportBBox()
  const bbox = formatBBox(viewport)
  // Below the threshold a task may group the trees; loading every tree there would be wasted.
  const showsTrees = useMapZoom() >= TREE_ZOOM_THRESHOLD
  const filters = useContributedMapFilters(treeObject)
  const { data } = useQuery({
    ...treeQueries.markers({ bbox: viewport, filters }),
    enabled: showsTrees,
  })
  const markers = useMemo(() => (showsTrees ? (data?.data ?? []) : []), [showsTrees, data])
  const { coloring, decorate } = useContributedColoring(
    treeObject,
    showsTrees ? bbox : undefined,
    neutralColoring,
  )
  const points = useMemo(
    () => decorate(treePoints(markers, selectedId)),
    [decorate, markers, selectedId],
  )

  const openTree = useCallback(
    (treeId: string) => {
      navigate({ to: '/trees/$treeId', params: { treeId } }).catch((error) =>
        console.error('Navigation failed:', error),
      )
    },
    [navigate],
  )

  const clearSelection = useCallback(() => {
    if (!selectedId) return
    navigate({ to: '/map', search: (prev) => ({ ...prev, tree: undefined }) }).catch((error) =>
      console.error('Navigation failed:', error),
    )
  }, [navigate, selectedId])

  usePointLayer({
    id: LAYERS.treePoints,
    points,
    coloring,
    radius: TREE_RADIUS,
    minZoom: TREE_ZOOM_THRESHOLD,
    icon: TREE_ICON_LAYOUT,
    selection: 'stroke',
    onClick: openTree,
  })

  return (
    <>
      <ContributedMapLayers
        object={treeObject}
        bbox={bbox}
        ids={markers.map(({ id }) => id)}
        beforeId={LAYERS.treePoints}
      />
      <MapBackgroundClick onBackground={clearSelection} />
    </>
  )
}

export default TreesMapOverview
