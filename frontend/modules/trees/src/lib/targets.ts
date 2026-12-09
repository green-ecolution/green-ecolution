import type { TargetRefDto } from '@green-ecolution/backend-client'

export const TREES = 'trees'
export const TREE_KIND = 'tree'

export const treeObject = { module: TREES, kind: TREE_KIND } as const

export const treeTarget = (treeId: string): TargetRefDto => ({
  module: TREES,
  kind: TREE_KIND,
  id: treeId,
})

export const isTreeTarget = (target?: TargetRefDto | null): target is TargetRefDto =>
  target?.module === TREES && target.kind === TREE_KIND
