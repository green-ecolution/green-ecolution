import type { QueryKey } from '@tanstack/react-query'

/** Every key prefix the waste aggregates own; invalidate through this table. */
export const wasteRoots = {
  // The bins themselves belong to the bins module, the fill states ride on them.
  bin: [['waste-bins'], ['bins']],
  settings: [['waste-settings']],
} as const satisfies Record<string, readonly QueryKey[]>
