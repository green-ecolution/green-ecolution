import type { WateringStatus } from '@green-ecolution/backend-client'
import type { ExpressionSpecification } from 'maplibre-gl'
import {
  colorExpression,
  type MapColoring,
} from '@green-ecolution/module-kit/components/map-gl/coloring'

export const STATUS_COLORS: Record<WateringStatus, string> = {
  good: '#ACB63B',
  moderate: '#FFC434',
  bad: '#E44E4D',
  just_watered: '#747474',
  unknown: '#A2A2A2',
}

export const wateringStatusColoring: MapColoring = {
  property: 'status',
  fallback: STATUS_COLORS.unknown,
  groups: [
    [
      {
        value: 'bad',
        color: STATUS_COLORS.bad,
        labelKey: 'irrigation:enums.wateringStatus.bad.label',
      },
      {
        value: 'moderate',
        color: STATUS_COLORS.moderate,
        labelKey: 'irrigation:enums.wateringStatus.moderate.label',
      },
      {
        value: 'good',
        color: STATUS_COLORS.good,
        labelKey: 'irrigation:enums.wateringStatus.good.label',
      },
    ],
    [
      {
        value: 'just_watered',
        color: STATUS_COLORS.just_watered,
        labelKey: 'irrigation:enums.wateringStatus.just_watered.label',
      },
      {
        value: 'unknown',
        color: STATUS_COLORS.unknown,
        labelKey: 'irrigation:enums.wateringStatus.unknown.label',
      },
    ],
  ],
}

export const STATUS_COLOR_EXPRESSION: ExpressionSpecification =
  colorExpression(wateringStatusColoring)

// Below this zoom the map shows one marker per watering group; at/above it the
// groups give way to individual tree points.
export const TREE_ZOOM_THRESHOLD = 17

export const SOURCES = {
  clusterMarkers: 'gec-cluster-markers',
  clusterBoundaries: 'gec-cluster-boundaries',
  selectClusters: 'gec-select-clusters',
} as const

export const LAYERS = {
  clusterMarkers: 'gec-cluster-markers',
  clusterMarkerCount: 'gec-cluster-marker-count',
  boundaryFill: 'gec-boundary-fill',
  boundaryLine: 'gec-boundary-line',
  selectClusterPoints: 'gec-select-cluster-points',
  selectClusterCount: 'gec-select-cluster-count',
} as const

// A click on any of these opens something, so it does not count as a click on the background.
export const INTERACTIVE_LAYERS = [LAYERS.clusterMarkers, LAYERS.boundaryFill] as const
