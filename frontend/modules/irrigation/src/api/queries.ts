import { queryOptions } from '@tanstack/react-query'
import {
  ClusterBoundaryListResponse,
  ClusterMarkerListResponse,
  ClusterStatisticsResponse,
  EvaluationResponse,
  ListClustersRequest,
  ListResponseTreeClusterInListResponse,
  SensorResponse,
  SoilMoistureSeriesResponse,
  TreeClusterInListResponse,
  TreeClusterResponse,
  WateringStatus,
} from '@green-ecolution/backend-client'
import { sensorApi } from '@green-ecolution/module-kit/api/backendApi'
import { detailQuery, listQuery } from '@green-ecolution/module-kit/api/entityQueries'
import { isValidUuid } from '@green-ecolution/module-kit/api/queries'
import { clusterApi, evaluationApi } from './client'
import { fetchSensorsOfCluster } from './clusterMembers'
import { loadStopClusters } from './plans'

export { irrigationRoots } from './roots'

export const clusterQueries = {
  list: listQuery<ListClustersRequest, ListResponseTreeClusterInListResponse>(
    ['treeclusters', 'list'],
    (params) => clusterApi.listClusters(params),
  ),

  statistics: () =>
    queryOptions<ClusterStatisticsResponse>({
      queryKey: ['clusters', 'statistics'],
      queryFn: () => clusterApi.getClusterStatistics(),
      staleTime: 60_000,
    }),

  detail: detailQuery<TreeClusterResponse>(['treecluster'], (id) =>
    clusterApi.getCluster({ clusterId: id }),
  ),

  markers: () =>
    queryOptions<ClusterMarkerListResponse>({
      queryKey: ['clusters', 'markers'],
      queryFn: () => clusterApi.listClusterMarkers(),
      staleTime: 5 * 60_000,
    }),

  boundaries: () =>
    queryOptions<ClusterBoundaryListResponse>({
      queryKey: ['clusters', 'boundaries'],
      queryFn: () => clusterApi.listClusterBoundaries(),
      staleTime: 5 * 60_000,
    }),

  /** Under the core's `['sensors']` key, so a sensor change reaches it. */
  sensors: (id: string) =>
    queryOptions<SensorResponse[]>({
      queryKey: ['sensors', 'of-cluster', id],
      queryFn: () => fetchSensorsOfCluster(id),
      enabled: isValidUuid(id),
    }),

  soilMoisture: (id: string, params: { from?: Date; bucket: 'hour' | 'day' }) =>
    queryOptions<SoilMoistureSeriesResponse>({
      queryKey: [
        'treecluster',
        id,
        'soil-moisture',
        params.bucket,
        params.from?.toISOString() ?? 'default',
      ],
      queryFn: () =>
        clusterApi.getClusterSoilMoisture({
          clusterId: id,
          from: params.from,
          bucket: params.bucket,
        }),
      enabled: isValidUuid(id),
    }),

  /**
   * The clusters behind a plan's stops, in stop order, without those the reader
   * cannot see. Carries the stops it answers for, so a kept previous answer
   * still tells which of them stayed unresolved.
   */
  stops: (stops: string[]) =>
    queryOptions<{ stops: string[]; clusters: TreeClusterInListResponse[] }>({
      queryKey: ['treeclusters', 'stops', stops],
      queryFn: async () => ({ stops, clusters: await loadStopClusters(stops) }),
    }),

  suggested: () =>
    queryOptions<ListResponseTreeClusterInListResponse>({
      queryKey: ['treeclusters', 'list', { wateringStatus: [WateringStatus.Bad] }],
      queryFn: () =>
        clusterApi.listClusters({ wateringStatus: [WateringStatus.Bad], page: 1, perPage: 50 }),
    }),
}

export const fetchSensorIdsOfClusters = async (clusterIds: string[]): Promise<string[]> => {
  const perCluster = await Promise.all(
    clusterIds.map((clusterId) => clusterApi.listClusterSensorIds({ clusterId })),
  )
  return [...new Set(perCluster.flat())]
}

/** A module route, read against the soil of the tree's cluster; keyed below the sensor so its invalidation reaches it. */
export const sensorSoilMoistureQuery = (
  id: string,
  params: { from?: Date; bucket: 'hour' | 'day' },
) =>
  queryOptions<SoilMoistureSeriesResponse>({
    queryKey: [
      'sensor',
      id,
      'soil-moisture',
      params.bucket,
      params.from?.toISOString() ?? 'default',
    ],
    queryFn: () =>
      sensorApi.getSensorSoilMoisture({
        sensorId: id,
        from: params.from,
        bucket: params.bucket,
      }),
  })

export const evaluationQuery = () =>
  queryOptions<EvaluationResponse>({
    queryKey: ['evaluation'],
    queryFn: () => evaluationApi.getEvaluation(),
  })
