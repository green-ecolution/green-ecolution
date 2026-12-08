import type { FillStateDto } from '@green-ecolution/backend-client'
import type { MapColoring } from '@green-ecolution/module-kit/components/map-gl/coloring'

// Same palette as the irrigation status colours: red = act, green = fine, greys = nothing to do.
export const FILL_STATE_COLORS: Record<FillStateDto, string> = {
  full: '#E44E4D',
  normal: '#ACB63B',
  empty: '#747474',
  unknown: '#A2A2A2',
}

// The inventory's neutral bin color: a bin without an answer is not "unknown", it is just a bin.
const NEUTRAL_BIN_COLOR = '#747474'

export const fillStateColoring: MapColoring = {
  property: 'fillState',
  fallback: NEUTRAL_BIN_COLOR,
  groups: [
    [
      { value: 'full', color: FILL_STATE_COLORS.full, labelKey: 'waste:fillState.full' },
      { value: 'normal', color: FILL_STATE_COLORS.normal, labelKey: 'waste:fillState.normal' },
    ],
    [
      { value: 'empty', color: FILL_STATE_COLORS.empty, labelKey: 'waste:fillState.empty' },
      { value: 'unknown', color: FILL_STATE_COLORS.unknown, labelKey: 'waste:fillState.unknown' },
    ],
  ],
}
