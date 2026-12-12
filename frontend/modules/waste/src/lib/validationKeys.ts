/** Every key the Rust validators of this module can emit; the texts live under `waste:validation`. */
export const WASTE_VALIDATION_KEYS = [
  'waste.settings.full_threshold.outOfRange',
  'waste.settings.full_threshold.invalidFormat',
] as const satisfies readonly string[]
