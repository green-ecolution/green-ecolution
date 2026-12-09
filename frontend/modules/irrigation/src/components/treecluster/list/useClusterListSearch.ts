import { useCallback } from 'react'
import type { z } from 'zod'
import { getRouteApi } from '@tanstack/react-router'
import { ListClustersSortEnum } from '@green-ecolution/backend-client'
import { useListSearch } from '@green-ecolution/module-kit/components/general/list/useListSearch'
import type { treeclusterFilterSchema } from '../../../routes/_protected/irrigation/clusters'
import type { SortDirection } from '@green-ecolution/module-kit/components/general/list/ListSortMenu'

// getRouteApi instead of importing Route: the route module imports this hook,
// so a direct import would close a cycle.
const routeApi = getRouteApi('/_protected/irrigation/clusters/')

type ClusterSearch = z.infer<typeof treeclusterFilterSchema>

// Driest groups first: the list is where crews pick what to water next.
export const DEFAULT_CLUSTER_SORT = ListClustersSortEnum.WateringStatus

export const useClusterListSearch = () => {
  const { search, patch, setQuery } = useListSearch<ClusterSearch>(routeApi)

  const setSort = useCallback(
    (field: ListClustersSortEnum, direction: SortDirection) =>
      patch({ sort: field, order: direction }),
    [patch],
  )

  const setFilter = useCallback(
    (key: 'wateringStatuses' | 'regions' | 'soil', values: string[]) =>
      patch({ [key]: values.length > 0 ? values : undefined }),
    [patch],
  )

  const resetFilters = useCallback(
    () =>
      patch({
        q: undefined,
        wateringStatuses: undefined,
        regions: undefined,
        soil: undefined,
      }),
    [patch],
  )

  return { search, setQuery, setSort, setFilter, resetFilters }
}
