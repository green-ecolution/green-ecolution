import { EvaluationApi, TreeClustersApi } from '@green-ecolution/backend-client'
import { configuration } from '@green-ecolution/module-kit/api/backendApi'

export const clusterApi = new TreeClustersApi(configuration)
export const evaluationApi = new EvaluationApi(configuration)

export type { ClusterTreeResponse as Tree } from '@green-ecolution/backend-client'
export type { TreeClusterResponse as TreeCluster } from '@green-ecolution/backend-client'
export type { TreeClusterInListResponse as TreeClusterInList } from '@green-ecolution/backend-client'
export type { TreeClusterCreateRequest as TreeClusterCreate } from '@green-ecolution/backend-client'
export type { TreeClusterUpdateRequest as TreeClusterUpdate } from '@green-ecolution/backend-client'
export type { EvaluationResponse as Evaluation } from '@green-ecolution/backend-client'
