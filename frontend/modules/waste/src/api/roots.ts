import type { QueryKey } from '@tanstack/react-query'

/** Every key prefix the waste aggregates own; invalidate through this table. */
export const wasteRoots = {
  // Fill states only; the bins themselves belong to the bins module.
  bin: [['waste-bins']],
  settings: [['waste-settings']],
} as const satisfies Record<string, readonly QueryKey[]>
