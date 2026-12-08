import { queryOptions, useQuery } from '@tanstack/react-query'
import { WasteBinStatesApi, type BinStateResponse } from '@green-ecolution/backend-client'

export type BinStates = Record<string, BinStateResponse>

// Loaded on the first request: the manifest imports this file, and the backend configuration reaches the session.
const loadApi = async () => {
  const { configuration } = await import('@green-ecolution/module-kit/api/backendApi')
  return new WasteBinStatesApi(configuration)
}

// The backend's `ObjectIdsBody::MAX`. Not the kit's helper: that module reaches the registry, and this
// file is part of the manifest's import graph.
export const IDS_PER_REQUEST = 1000

const chunkIds = (ids: string[]) =>
  Array.from({ length: Math.ceil(ids.length / IDS_PER_REQUEST) }, (_, index) =>
    ids.slice(index * IDS_PER_REQUEST, (index + 1) * IDS_PER_REQUEST),
  )

export const binStatesByIds = (ids: string[]) =>
  queryOptions<BinStates>({
    queryKey: ['waste-bins', 'states', 'ids', ids],
    queryFn: async () => {
      const api = await loadApi()
      const answers = await Promise.all(
        chunkIds(ids).map((chunk) => api.binStatesByIds({ objectIdsBody: { ids: chunk } })),
      )
      return Object.assign({}, ...answers) as BinStates
    },
  })

export const binStatesInBbox = (bbox: string) =>
  queryOptions<BinStates>({
    queryKey: ['waste-bins', 'states', 'bbox', bbox],
    queryFn: async () => (await loadApi()).binStatesInBbox({ bbox }),
  })

export function useBinStates(ids: string[]) {
  const { data, isLoading, isError, refetch } = useQuery({
    ...binStatesByIds(ids),
    enabled: ids.length > 0,
  })
  return { states: data, loading: isLoading, isError, refetch }
}
