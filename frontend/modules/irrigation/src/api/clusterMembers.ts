import { ResponseError } from '@green-ecolution/backend-client'
import type { ClusterTreeResponse, SensorResponse } from '@green-ecolution/backend-client'
import { sensorApi } from '@green-ecolution/module-kit/api/backendApi'
import { fetchByIds } from '@green-ecolution/module-kit/api/entityQueries'
import { clusterApi } from './client'

/** A member tree of a cluster with the sensor on it, which the trees inventory owns. */
export interface ClusterMember extends ClusterTreeResponse {
  sensor?: SensorResponse
}

/** Empty for a reader without `sensor:read`: the cluster still shows, only without readings. */
export const fetchSensorsOfCluster = async (clusterId: string): Promise<SensorResponse[]> => {
  const ids = await clusterApi.listClusterSensorIds({ clusterId })
  try {
    return await fetchByIds(
      ids,
      async (chunk) => (await sensorApi.listSensors({ id: chunk, perPage: chunk.length })).data,
      (sensor) => sensor.id,
    )
  } catch (error) {
    if (error instanceof ResponseError && error.response.status === 403) return []
    throw error
  }
}

export const withSensors = (
  trees: readonly ClusterTreeResponse[],
  sensors: readonly SensorResponse[],
): ClusterMember[] => {
  const byTree = new Map(
    sensors.flatMap((sensor) => (sensor.target ? [[sensor.target.id, sensor] as const] : [])),
  )
  return trees.map((tree) => ({ ...tree, sensor: byTree.get(tree.id) }))
}
