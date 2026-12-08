import { useCallback } from 'react'
import type { z } from 'zod'
import { getRouteApi } from '@tanstack/react-router'
import { useListSearch } from '@green-ecolution/module-kit/components/general/list/useListSearch'
import type { SortDirection } from '@green-ecolution/module-kit/components/general/list/ListSortMenu'
import type { treeFilterSchema } from '../../../routes/_protected/trees'

// getRouteApi instead of importing Route: the route module imports this hook,
// so a direct import would close a cycle.
const routeApi = getRouteApi('/_protected/trees/')

type TreeSearch = z.infer<typeof treeFilterSchema>

export const useTreeListSearch = () => {
  const { search, patch, setQuery } = useListSearch<TreeSearch>(routeApi)

  const setSort = useCallback(
    (field: string, direction: SortDirection) => patch({ sort: field, order: direction }),
    [patch],
  )

  const setFilter = useCallback(
    (key: 'plantingYears', values: number[]) =>
      patch({ [key]: values.length > 0 ? values : undefined }),
    [patch],
  )

  const setHasSensor = useCallback(
    (value: boolean | undefined) => patch({ hasSensor: value }),
    [patch],
  )

  /** A filter a task contributes, kept under its `<task>.<name>` key. */
  const setParam = useCallback(
    (param: string, values: string[]) => patch({ [param]: values.length > 0 ? values : undefined }),
    [patch],
  )

  const resetFilters = useCallback(
    (contributedParams: readonly string[] = []) =>
      patch({
        q: undefined,
        hasSensor: undefined,
        plantingYears: undefined,
        ...Object.fromEntries(contributedParams.map((param) => [param, undefined])),
      }),
    [patch],
  )

  return {
    search,
    setQuery,
    setSort,
    setFilter,
    setHasSensor,
    setParam,
    resetFilters,
  }
}
