import type { FillStateDto, WasteBinResponse } from '@green-ecolution/backend-client'
import type { MapColoring } from '@green-ecolution/module-kit/components/map-gl/coloring'
import type { MapPoint } from '@green-ecolution/module-kit/components/map-gl/layers/usePointLayer'

export const SOURCES = { bins: 'waste-bins' } as const
export const LAYERS = { bins: 'waste-bins', selected: 'waste-bins-selected' } as const

// A click on this layer opens the popup, so it does not count as a background click.
export const INTERACTIVE_LAYERS = [LAYERS.bins] as const

// Same palette as the irrigation status colours: red = act, green = fine, greys = nothing to do.
export const FILL_STATE_COLORS: Record<FillStateDto, string> = {
  full: '#E44E4D',
  normal: '#ACB63B',
  empty: '#747474',
  unknown: '#A2A2A2',
}

export const fillStateColoring: MapColoring = {
  property: 'fillState',
  fallback: FILL_STATE_COLORS.unknown,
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

export const binPoints = (bins: WasteBinResponse[], selectedId?: string): MapPoint[] =>
  bins.map((bin) => ({
    id: bin.id,
    latitude: bin.latitude,
    longitude: bin.longitude,
    properties: { fillState: bin.fillState, number: bin.number },
    selected: bin.id === selectedId,
  }))
