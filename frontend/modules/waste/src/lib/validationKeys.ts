/** Every key the Rust validators of this module can emit; the texts live under `waste:validation`. */
export const WASTE_VALIDATION_KEYS = [
  'settings.full_threshold.outOfRange',
  'settings.full_threshold.invalidFormat',
] as const satisfies readonly string[]
