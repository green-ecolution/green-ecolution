import { useCallback } from 'react'
import { getRouteApi } from '@tanstack/react-router'
import type { ListSensorsSortEnum } from '@green-ecolution/backend-client'
import type { SortDirection } from '@green-ecolution/module-kit/components/general/list/ListSortMenu'
import {
  ACTIVATED_ONLY_FILTERS,
  MODULE_FILTER_PARAMS,
  type SensorListView,
} from '@green-ecolution/module-kit/components/sensor/list/sensorListView'

// getRouteApi instead of importing Route: the route module imports this hook,
// so a direct import would close a cycle.
const routeApi = getRouteApi('/_protected/sensors/')

type SensorSearch = ReturnType<typeof routeApi.useSearch>

export const useSensorListSearch = () => {
  const search = routeApi.useSearch()
  const navigate = routeApi.useNavigate()

  // Every setter resets `page`: a filter change can shrink the result below
  // the current page, which would otherwise render an empty list.
  const patch = useCallback(
    (next: Partial<SensorSearch>, replace = false) => {
      navigate({
        search: (prev) => ({ ...prev, ...next, page: 1 }),
        replace,
      }).catch((error) => console.error('Navigation failed:', error))
    },
    [navigate],
  )

  const setQuery = useCallback(
    (q: string) => patch({ q: q.length > 0 ? q : undefined }, true),
    [patch],
  )

  const setSort = useCallback(
    (field: ListSensorsSortEnum, direction: SortDirection) =>
      patch({ sort: field, order: direction }),
    [patch],
  )

  /** Also writes a module filter's param, which the core schema keeps untyped. */
  const setFilter = useCallback(
    (key: 'statuses' | 'modelIds' | 'dataHealth' | (string & {}), values: string[]) =>
      patch({ [key]: values.length > 0 ? values : undefined }),
    [patch],
  )

  const setAttached = useCallback(
    (value: boolean | undefined) => patch({ attached: value }),
    [patch],
  )

  const setView = useCallback(
    (view: SensorListView) =>
      patch({ ...ACTIVATED_ONLY_FILTERS, view: view === 'activated' ? undefined : view }),
    [patch],
  )

  const resetFilters = useCallback(
    () =>
      patch({
        q: undefined,
        statuses: undefined,
        modelIds: undefined,
        dataHealth: undefined,
        attached: undefined,
        ...Object.fromEntries(MODULE_FILTER_PARAMS.map((param) => [param, undefined])),
      }),
    [patch],
  )

  return { search, setQuery, setSort, setFilter, setAttached, setView, resetFilters }
}
