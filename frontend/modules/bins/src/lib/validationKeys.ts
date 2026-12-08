/** Every key the Rust validators of this module can emit; the texts live under `bins:validation`. */
export const BINS_VALIDATION_KEYS = [
  'bins.bin.number.empty',
  'bins.bin.number.tooLong',
  'bins.bin.volume.outOfRange',
  'bins.bin.volume.invalidFormat',
  'bins.bin.depth.outOfRange',
  'bins.bin.depth.invalidFormat',
] as const satisfies readonly string[]
