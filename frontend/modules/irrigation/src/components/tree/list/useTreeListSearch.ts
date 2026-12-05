import { useCallback } from 'react'
import type { z } from 'zod'
import { getRouteApi } from '@tanstack/react-router'
import type { ListTreesSortEnum } from '@green-ecolution/backend-client'
import { useListSearch } from '@green-ecolution/module-kit/components/general/list/useListSearch'
import type { treeFilterSchema } from '../../../routes/_protected/trees'
import type { SortDirection } from '@green-ecolution/module-kit/components/general/list/ListSortMenu'

// getRouteApi instead of importing Route: the route module imports this hook,
// so a direct import would close a cycle.
const routeApi = getRouteApi('/_protected/trees/')

type TreeSearch = z.infer<typeof treeFilterSchema>

export const useTreeListSearch = () => {
  const { search, patch, setQuery } = useListSearch<TreeSearch>(routeApi)

  const setSort = useCallback(
    (field: ListTreesSortEnum, direction: SortDirection) =>
      patch({ sort: field, order: direction }),
    [patch],
  )

  const setFilter = useCallback(
    (key: 'wateringStatuses' | 'clusterIds' | 'plantingYears', values: unknown[]) =>
      patch({ [key]: values.length > 0 ? values : undefined }),
    [patch],
  )

  const setHasSensor = useCallback(
    (value: boolean | undefined) => patch({ hasSensor: value }),
    [patch],
  )

  const setHasCluster = useCallback(
    (value: boolean | undefined) => patch({ hasCluster: value }),
    [patch],
  )

  // clusterIds and hasCluster are mutually exclusive; patched together so a
  // switch between them is one navigation, not two racing ones.
  const setClusterAssignment = useCallback(
    (next: { clusterIds?: string[]; hasCluster?: boolean }) =>
      patch({
        clusterIds: next.clusterIds && next.clusterIds.length > 0 ? next.clusterIds : undefined,
        hasCluster: next.hasCluster,
      }),
    [patch],
  )

  const resetFilters = useCallback(
    () =>
      patch({
        q: undefined,
        wateringStatuses: undefined,
        clusterIds: undefined,
        plantingYears: undefined,
        hasCluster: undefined,
        hasSensor: undefined,
      }),
    [patch],
  )

  return {
    search,
    setQuery,
    setSort,
    setFilter,
    setHasSensor,
    setHasCluster,
    setClusterAssignment,
    resetFilters,
  }
}
