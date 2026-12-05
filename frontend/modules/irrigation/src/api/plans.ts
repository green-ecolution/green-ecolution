import type { TreeClusterInListResponse } from '@green-ecolution/backend-client'
import { fetchByIds } from '@green-ecolution/module-kit/api/entityQueries'
import { clusterApi } from './client'

const PAGE = 100

/**
 * The clusters behind a plan's stops, in stop order. Stops the reader may not
 * see, or that were deleted, are simply missing from the result.
 */
export const loadStopClusters = (stops: string[]): Promise<TreeClusterInListResponse[]> =>
  fetchByIds(
    stops,
    async (ids) => (await clusterApi.listClusters({ id: ids, perPage: PAGE })).data,
    (cluster) => cluster.id,
    PAGE,
  )
