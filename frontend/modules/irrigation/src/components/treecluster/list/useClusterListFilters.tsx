import { useQuery } from '@tanstack/react-query'
import { useTranslation } from 'react-i18next'
import {
  ListClustersSortEnum,
  SoilCondition,
  WateringStatus,
} from '@green-ecolution/backend-client'
import ListSortMenu from '@green-ecolution/module-kit/components/general/list/ListSortMenu'
import type { ListFilterSpec } from '@green-ecolution/module-kit/components/general/list/listFilters'
import { regionsQuery } from '@green-ecolution/module-kit/api/queries'
import { useWateringStatusDetails } from '../../../hooks/details/useDetailsForWateringStatus'
import {
  useSoilConditionLabel,
  useSoilConditionOptions,
} from '../../../hooks/details/useDetailsForSoilCondition'
import { DEFAULT_CLUSTER_SORT, useClusterListSearch } from './useClusterListSearch'

export const useClusterListFilters = () => {
  const { t } = useTranslation('treecluster')
  const { search, setSort, setFilter } = useClusterListSearch()
  const getWateringStatusDetails = useWateringStatusDetails()
  const getSoilConditionLabel = useSoilConditionLabel()
  const soilConditionOptions = useSoilConditionOptions()

  const { data: regions } = useQuery(regionsQuery())

  const regionOptions = (regions?.data ?? []).map((region) => ({
    value: String(region.id),
    label: region.name,
  }))

  const filters: ListFilterSpec[] = [
    {
      id: 'status',
      label: t('list.filterStatus'),
      options: Object.values(WateringStatus).map((status) => ({
        value: status,
        label: getWateringStatusDetails(status).label,
      })),
      value: search.wateringStatuses ?? [],
      onChange: (values) => setFilter('wateringStatuses', values),
    },
    {
      id: 'region',
      label: t('list.filterRegion'),
      options: regionOptions,
      value: search.regions ?? [],
      onChange: (values) => setFilter('regions', values),
      chipLabel: (id) =>
        regionOptions.find((option) => option.value === id)?.label ?? t('list.regionUnknown'),
    },
    {
      id: 'soil',
      label: t('list.filterSoil'),
      options: soilConditionOptions.map((option) => ({
        value: option.value,
        label: option.label,
      })),
      value: search.soil ?? [],
      onChange: (values) => setFilter('soil', values),
      chipLabel: (soil) => getSoilConditionLabel(soil as SoilCondition),
    },
  ]

  const sortOptions: { value: ListClustersSortEnum; label: string }[] = [
    { value: ListClustersSortEnum.WateringStatus, label: t('list.sortWateringStatus') },
    { value: ListClustersSortEnum.Name, label: t('list.sortName') },
    { value: ListClustersSortEnum.Moisture, label: t('list.sortMoisture') },
    { value: ListClustersSortEnum.Trees, label: t('list.sortTrees') },
    { value: ListClustersSortEnum.LastWatered, label: t('list.sortLastWatered') },
  ]

  const sort = (
    <ListSortMenu
      options={sortOptions}
      field={search.sort ?? DEFAULT_CLUSTER_SORT}
      direction={search.order ?? 'asc'}
      onChange={setSort}
    />
  )

  return { filters, sort }
}
