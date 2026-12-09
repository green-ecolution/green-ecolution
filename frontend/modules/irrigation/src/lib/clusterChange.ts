import type { QueryKey } from '@tanstack/react-query'
import { queryRoots } from '@green-ecolution/module-kit/api/queries'
import { treesRoots } from '@green-ecolution/module-trees/public'
import { irrigationRoots } from '../api/roots'

/**
 * Creating, changing, moving or deleting a group moves trees in or out of it: the groups, the
 * watering states and lists of the trees, and the sensors joined through the group follow.
 */
export const clusterChangeRoots: readonly QueryKey[] = [
  ...irrigationRoots.cluster,
  ...irrigationRoots.treeState,
  ...treesRoots.tree,
  ...queryRoots.sensor,
]
