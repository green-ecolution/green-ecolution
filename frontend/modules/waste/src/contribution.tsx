import { defineObjectContribution } from '@green-ecolution/module-kit/modules/defineObjectContribution'
import type { BinStateResponse } from '@green-ecolution/backend-client'
import { binStatesByIds, binStatesInBbox } from './api/states'
import BinFillSection from './components/BinFillSection'
import FillStateBadge from './components/FillStateBadge'
import { fillStateColoring } from './lib/mapStyle'
import { BIN_KIND } from './lib/targets'

const fillStateOptions = (['full', 'normal', 'empty', 'unknown'] as const).map((value) => ({
  value,
  labelKey: `waste:fillState.${value}` as const,
}))

export const binFillContribution = defineObjectContribution<BinStateResponse>({
  kind: BIN_KIND,
  statesByIds: binStatesByIds,
  statesInBbox: binStatesInBbox,
  Badge: FillStateBadge,
  DetailSection: BinFillSection,
  PickerLine: FillStateBadge,
  SensorLine: FillStateBadge,
  filters: [
    {
      name: 'fill_state',
      labelKey: 'waste:list.filterFillState',
      options: fillStateOptions,
    },
  ],
  coloring: {
    labelKey: 'waste:map.legendHeading',
    coloring: fillStateColoring,
    // Matches no legend entry, so a bin without an answer takes the coloring's neutral fallback.
    toValue: (state) => state?.fillState ?? 'none',
  },
  town: async () => (await import('./town')).default,
})
