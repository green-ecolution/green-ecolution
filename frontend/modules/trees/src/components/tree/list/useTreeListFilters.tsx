import { useQuery } from '@tanstack/react-query'
import { useTranslation } from 'react-i18next'
import ListSortMenu, {
  type SortOption,
} from '@green-ecolution/module-kit/components/general/list/ListSortMenu'
import type { ListFilterSpec } from '@green-ecolution/module-kit/components/general/list/listFilters'
import { useContributedFilters } from '@green-ecolution/module-kit/components/general/objects/useContributedFilters'
import {
  useContributedSorts,
  useEffectiveSort,
} from '@green-ecolution/module-kit/components/general/objects/useContributedSorts'
import SensorIcon from '@green-ecolution/module-kit/components/icons/Sensor'
import { treeQueries } from '../../../api/queries'
import { treeObject } from '../../../lib/targets'
import { useTreeListSearch } from './useTreeListSearch'

export const OWN_SORTS = ['number', 'species', 'planting_year'] as const

export const useTreeListFilters = () => {
  const { t } = useTranslation('trees')
  const { search, setSort, setFilter, setHasSensor, setParam, resetFilters } = useTreeListSearch()
  const { data: plantingYears } = useQuery(treeQueries.plantingYears())
  const contributed = useContributedFilters(treeObject, search, setParam)
  const contributedSorts = useContributedSorts(treeObject)
  const sortField = useEffectiveSort(treeObject, OWN_SORTS, search.sort)

  const years = search.plantingYears ?? []

  const filters: ListFilterSpec[] = [
    {
      id: 'sensor',
      label: t('list.filterSensor'),
      mode: 'single',
      icon: SensorIcon,
      options: [
        { value: 'true', label: t('list.sensorOptionWith') },
        { value: 'false', label: t('list.sensorOptionWithout') },
      ],
      value: search.hasSensor === undefined ? [] : [String(search.hasSensor)],
      onChange: (values) =>
        setHasSensor(values[0] === undefined ? undefined : values[0] === 'true'),
    },
    {
      id: 'planting-year',
      label: t('list.filterPlantingYear'),
      options: (plantingYears ?? []).map((year) => ({
        value: String(year),
        label: String(year),
      })),
      value: years.map(String),
      onChange: (values) => setFilter('plantingYears', values.map(Number)),
      chipLabel: (year) => `${t('list.filterPlantingYear')} ${year}`,
    },
    ...contributed.specs,
  ]

  const sortOptions: SortOption[] = [
    { value: 'number', label: t('list.sortNumber') },
    { value: 'species', label: t('list.sortSpecies') },
    { value: 'planting_year', label: t('list.sortPlantingYear') },
    ...contributedSorts,
  ]

  const sort = (
    <ListSortMenu
      options={sortOptions}
      field={sortField ?? 'number'}
      direction={search.order ?? 'asc'}
      onChange={setSort}
    />
  )

  const contributedParams = [
    ...contributed.specs.map(({ id }) => id),
    ...contributed.customFilters.map(({ id }) => id),
  ]

  return {
    filters,
    customFilters: contributed.customFilters,
    params: contributed.params,
    sort,
    sortField,
    reset: () => resetFilters(contributedParams),
  }
}
