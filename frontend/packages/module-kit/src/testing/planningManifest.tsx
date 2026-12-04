import { MapPin } from 'lucide-react'
import type { ModuleManifest, ModulePlanning } from '../modules/types'
import { probeKey, probeModule, probeResource } from './probeManifest'

const slot = (name: string) => {
  const Slot = () => <div data-testid={name} />
  Slot.displayName = name
  return Slot
}

/** A planning module whose slots render only a test id, so core tests see which slot it uses. */
export function probePlanning(overrides: Partial<ModulePlanning> = {}): ModulePlanning {
  return {
    planResource: probeResource('probe_plan'),
    capacityKind: 'liquid',
    labelKey: probeKey('label'),
    stopsLabelKey: probeKey('planning.stopsLabel'),
    stopCountLabelKey: probeKey('planning.stopCountLabel'),
    stopCountKey: probeKey('planning.stopCount'),
    stopIcon: MapPin,
    invalidateOnStatusChange: [],
    stopPickerPaths: [],
    SuggestionsColumn: slot('suggestions'),
    StopList: slot('stop-list'),
    PlanSummary: slot('plan-summary'),
    StopPicker: slot('stop-picker'),
    RouteOverlay: slot('route-overlay'),
    OutcomeInput: slot('outcome-input'),
    ...overrides,
  }
}

export function probeManifest(
  key: string,
  planning: Partial<ModulePlanning> = {},
): ModuleManifest & { planning: ModulePlanning } {
  return {
    ...probeModule(key),
    planning: probePlanning({
      SuggestionsColumn: slot(`suggestions-${key}`),
      StopList: slot(`stop-list-${key}`),
      PlanSummary: slot(`plan-summary-${key}`),
      StopPicker: slot(`stop-picker-${key}`),
      RouteOverlay: slot(`route-overlay-${key}`),
      OutcomeInput: slot(`outcome-input-${key}`),
      ...planning,
    }),
  }
}
