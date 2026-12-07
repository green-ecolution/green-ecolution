import { useMemo } from 'react'
import type { ExpressionSpecification } from 'maplibre-gl'
import type { WateringStatus } from '@green-ecolution/backend-client'
import {
  usePointLayer,
  type MapPoint,
} from '@green-ecolution/module-kit/components/map-gl/layers/usePointLayer'
import { TREE_ICON, wateringStatusColoring } from '../../../lib/mapStyle'

export interface TreeMarkerPoint {
  id: string
  longitude: number
  latitude: number
  status: WateringStatus
  // Dimmed and non-selectable (e.g. a tree that already has a sensor).
  disabled?: boolean
  selected?: boolean
}

export interface UseTreeMarkerLayerOptions {
  trees: TreeMarkerPoint[]
  id: string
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

const toPoints = (trees: TreeMarkerPoint[]): MapPoint[] =>
  trees.map((t) => ({
    id: t.id,
    longitude: t.longitude,
    latitude: t.latitude,
    properties: { status: t.status },
    selected: t.selected,
    disabled: t.disabled,
  }))

// Renders trees as a watering-status circle topped by the shared white tree icon.
// The main map and the sensor assign dialog both drive it; selection is the
// green stroke, so callers without selection get the plain main-map styling.
const useTreeMarkerLayer = ({
  trees,
  id,
  minZoom,
  circleRadius = DEFAULT_CIRCLE_RADIUS,
  iconSize = DEFAULT_ICON_SIZE,
  onTreeClick,
  interactive = true,
}: UseTreeMarkerLayerOptions) => {
  const points = useMemo(() => toPoints(trees), [trees])
  const icon = useMemo(() => ({ image: TREE_ICON, size: iconSize }), [iconSize])

  usePointLayer({
    id,
    points,
    coloring: wateringStatusColoring,
    radius: circleRadius,
    minZoom,
    icon,
    selection: 'stroke',
    interactive,
    onClick: onTreeClick,
  })
}

export default useTreeMarkerLayer
