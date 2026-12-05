import { useCallback, useMemo } from 'react'
import type { z } from 'zod'
import { getRouteApi } from '@tanstack/react-router'
import { ListVehiclesArchiveEnum, ListVehiclesSortEnum } from '@green-ecolution/backend-client'
import { useListSearch } from '@green-ecolution/module-kit/components/general/list/useListSearch'
import type { vehicleFilterSchema } from '@/routes/_protected/vehicles'
import type { SortDirection } from '@green-ecolution/module-kit/components/general/list/ListSortMenu'

// getRouteApi instead of importing Route: the route module imports this hook,
// so a direct import would close a cycle.
const routeApi = getRouteApi('/_protected/vehicles/')

type VehicleSearch = z.infer<typeof vehicleFilterSchema>

const CAPACITY_SORT = 'capacity:'

/**
 * The toolbar offers one sort option per capacity kind; the URL keeps the kind
 * in its own parameter, as the API expects it.
 */
export function sortOptionOf(search: { sort?: string; capacityKind?: string }): string {
  if (search.sort === ListVehiclesSortEnum.Capacity) {
    return search.capacityKind
      ? `${CAPACITY_SORT}${search.capacityKind}`
      : ListVehiclesSortEnum.NumberPlate
  }
  return search.sort ?? ListVehiclesSortEnum.NumberPlate
}

export const capacitySortOption = (kind: string) => `${CAPACITY_SORT}${kind}`

export const useVehicleListSearch = () => {
  const { search: rawSearch, patch, setQuery } = useListSearch<VehicleSearch>(routeApi)

  // A hand-edited URL can carry the enum's explicit default value; treat it
  // the same as the implicit default so toolbar and filter logic agree.
  const search = useMemo(
    () =>
      rawSearch.archive === ListVehiclesArchiveEnum.Active
        ? { ...rawSearch, archive: undefined }
        : rawSearch,
    [rawSearch],
  )

  const setSort = useCallback(
    (option: string, direction: SortDirection) =>
      option.startsWith(CAPACITY_SORT)
        ? patch({
            sort: ListVehiclesSortEnum.Capacity,
            capacityKind: option.slice(CAPACITY_SORT.length),
            order: direction,
          })
        : patch({
            sort: option as ListVehiclesSortEnum,
            capacityKind: undefined,
            order: direction,
          }),
    [patch],
  )

  const setFilter = useCallback(
    (key: 'statuses' | 'types' | 'drivingLicenses', values: string[]) =>
      patch({ [key]: values.length > 0 ? values : undefined }),
    [patch],
  )

  const setArchive = useCallback(
    (value: ListVehiclesArchiveEnum | undefined) => patch({ archive: value }),
    [patch],
  )

  const resetFilters = useCallback(
    () =>
      patch({
        q: undefined,
        statuses: undefined,
        types: undefined,
        drivingLicenses: undefined,
        archive: undefined,
      }),
    [patch],
  )

  return { search, setQuery, setSort, setFilter, setArchive, resetFilters }
}
