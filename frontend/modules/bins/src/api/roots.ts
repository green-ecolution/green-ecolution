import type { QueryKey } from '@tanstack/react-query'

/** Every key prefix the bins aggregates own; invalidate through this table. */
export const binRoots = {
  bin: [['bins']],
} as const satisfies Record<string, readonly QueryKey[]>
