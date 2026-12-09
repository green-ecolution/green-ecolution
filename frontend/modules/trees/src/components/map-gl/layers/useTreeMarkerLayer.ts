import { useMemo } from 'react'
import type { ExpressionSpecification } from 'maplibre-gl'
import type { MapColoring } from '@green-ecolution/module-kit/components/map-gl/coloring'
import {
  usePointLayer,
  type MapPoint,
} from '@green-ecolution/module-kit/components/map-gl/layers/usePointLayer'
import { neutralColoring, TREE_ICON } from '../../../lib/mapStyle'

export interface TreeMarkerPoint {
  id: string
  longitude: number
  latitude: number
  /** Feature properties `coloring` reads, e.g. the state a task colors by. */
  properties?: MapPoint['properties']
  // Dimmed and non-selectable (e.g. a tree that already has a sensor).
  disabled?: boolean
  selected?: boolean
}

export interface UseTreeMarkerLayerOptions {
  trees: TreeMarkerPoint[]
  id: string
  /** Neutral without one; pass a stable value, a new identity rebuilds the layer. */
  coloring?: MapColoring
  minZoom?: number
  circleRadius?: ExpressionSpecification
  iconSize?: ExpressionSpecification
  onTreeClick?: (treeId: string) => void
  interactive?: boolean
}

const DEFAULT_CIRCLE_RADIUS: ExpressionSpecification = [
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

const DEFAULT_ICON_SIZE: ExpressionSpecification = [
  'interpolate',
  ['linear'],
  ['zoom'],
  17,
  0.46,
  19,
  0.72,
  22,
  0.95,
]

// Renders trees as a colored circle topped by the shared white tree icon. Selection
// is the green stroke, so callers without selection get the plain main-map styling.
const useTreeMarkerLayer = ({
  trees,
  id,
  coloring = neutralColoring,
  minZoom,
  circleRadius = DEFAULT_CIRCLE_RADIUS,
  iconSize = DEFAULT_ICON_SIZE,
  onTreeClick,
  interactive = true,
}: UseTreeMarkerLayerOptions) => {
  const icon = useMemo(() => ({ image: TREE_ICON, size: iconSize }), [iconSize])

  usePointLayer({
    id,
    points: trees,
    coloring,
    radius: circleRadius,
    minZoom,
    icon,
    selection: 'stroke',
    interactive,
    onClick: onTreeClick,
  })
}

export default useTreeMarkerLayer
