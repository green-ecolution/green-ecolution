/** Every key the Rust validators of this module can emit; the texts live under `trees:validation`. */
export const TREES_VALIDATION_KEYS = [
  'trees.tree.species.empty',
  'trees.tree.species.tooShort',
  'trees.tree.species.tooLong',
  'trees.tree.number.empty',
  'trees.tree.number.tooShort',
  'trees.tree.number.tooLong',
  'trees.tree.planting_year.outOfRange',
  'trees.tree.planting_year.invalidFormat',
] as const satisfies readonly string[]
