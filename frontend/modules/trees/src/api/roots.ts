import type { QueryKey } from '@tanstack/react-query'

/** Every key prefix the trees aggregates own; invalidate through this table. */
export const treesRoots = {
  tree: [['tree'], ['trees'], ['planting-years']],
} as const satisfies Record<string, readonly QueryKey[]>
