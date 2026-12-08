import type { BinResponse } from '@green-ecolution/backend-client'
import type { MapColoring } from '@green-ecolution/module-kit/components/map-gl/coloring'
import type { MapPoint } from '@green-ecolution/module-kit/components/map-gl/layers/usePointLayer'

export const LAYERS = { bins: 'bins' } as const

// A click on this layer opens the popup, so it does not count as a background click.
export const INTERACTIVE_LAYERS = [LAYERS.bins] as const

export const NEUTRAL_BIN_COLOR = '#747474'

// Without a task coloring the inventory only shows where the bins are.
export const neutralColoring: MapColoring = {
  property: 'neutral',
  fallback: NEUTRAL_BIN_COLOR,
  groups: [],
}

export const binPoints = (bins: BinResponse[], selectedId?: string): MapPoint[] =>
  bins.map((bin) => ({
    id: bin.id,
    latitude: bin.latitude,
    longitude: bin.longitude,
    properties: { number: bin.number },
    selected: bin.id === selectedId,
  }))
