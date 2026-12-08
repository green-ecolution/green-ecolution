import { queryOptions } from '@tanstack/react-query'
import { IrrigationTreeStatesApi, type TreeStateResponse } from '@green-ecolution/backend-client'

export type TreeStates = Record<string, TreeStateResponse>

// Loaded on the first request: the manifest imports this file, and the backend configuration reaches the session.
const loadApi = async () => {
  const { configuration } = await import('@green-ecolution/module-kit/api/backendApi')
  return new IrrigationTreeStatesApi(configuration)
}

// The backend's `ObjectIdsBody::MAX`. Not the kit's helper: that module reaches the registry, and this
// file is part of the manifest's import graph.
export const IDS_PER_REQUEST = 1000

const chunkIds = (ids: string[]) =>
  Array.from({ length: Math.ceil(ids.length / IDS_PER_REQUEST) }, (_, index) =>
    ids.slice(index * IDS_PER_REQUEST, (index + 1) * IDS_PER_REQUEST),
  )

export const treeStatesByIds = (ids: string[]) =>
  queryOptions<TreeStates>({
    queryKey: ['irrigation-trees', 'states', 'ids', ids],
    queryFn: async () => {
      const api = await loadApi()
      const answers = await Promise.all(
        chunkIds(ids).map((chunk) => api.treeStatesByIds({ objectIdsBody: { ids: chunk } })),
      )
      return Object.assign({}, ...answers) as TreeStates
    },
  })

export const treeStatesInBbox = (bbox: string) =>
  queryOptions<TreeStates>({
    queryKey: ['irrigation-trees', 'states', 'bbox', bbox],
    queryFn: async () => (await loadApi()).treeStatesInBbox({ bbox }),
  })
