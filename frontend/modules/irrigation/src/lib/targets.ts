import type { TargetRefDto } from '@green-ecolution/backend-client'

export const IRRIGATION = 'irrigation'
export const CLUSTER_KIND = 'cluster'

// The manifest and the contribution sit in the core bundle next to the registry. The public
// surface of trees reaches back to that registry, so they spell the inventory out; a test pins
// the two to the constants trees publishes.
export const TREES_MODULE = 'trees'
export const TREE_KIND = 'tree'

export const treeObject = { module: TREES_MODULE, kind: TREE_KIND } as const

export const clusterTarget = (clusterId: string): TargetRefDto => ({
  module: IRRIGATION,
  kind: CLUSTER_KIND,
  id: clusterId,
})
