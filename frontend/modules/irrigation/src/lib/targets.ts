import type { TargetRefDto } from '@green-ecolution/backend-client'

export const IRRIGATION = 'irrigation'
export const CLUSTER_KIND = 'cluster'

export const clusterTarget = (clusterId: string): TargetRefDto => ({
  module: IRRIGATION,
  kind: CLUSTER_KIND,
  id: clusterId,
})
