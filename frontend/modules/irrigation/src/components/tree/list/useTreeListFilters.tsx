import { FolderClosed } from 'lucide-react'
import { useQueries, useQuery } from '@tanstack/react-query'
import { useTranslation } from 'react-i18next'
import { ListTreesSortEnum, WateringStatus } from '@green-ecolution/backend-client'
import ListSortMenu from '@green-ecolution/module-kit/components/general/list/ListSortMenu'
import type { ListFilterSpec } from '@green-ecolution/module-kit/components/general/list/listFilters'
import SensorIcon from '@green-ecolution/module-kit/components/icons/Sensor'
import { clusterQueries, treeQueries } from '../../../api/queries'
import { useWateringStatusDetails } from '../../../hooks/details/useDetailsForWateringStatus'
import { useTreeListSearch } from './useTreeListSearch'

export const useTreeListFilters = () => {
  const { t } = useTranslation('tree')
  const { search, setSort, setFilter, setHasSensor, setClusterAssignment } = useTreeListSearch()
  const getWateringStatusDetails = useWateringStatusDetails()

  const { data: clusterPage } = useQuery(clusterQueries.list({ perPage: 100 }))
  const { data: plantingYears } = useQuery(treeQueries.plantingYears())

  const clusterOptions = (clusterPage?.data ?? []).map((cluster) => ({
    value: String(cluster.id),
    label: cluster.name,
  }))
  // A cluster selected via a shared link can sit outside the first 100
  // clusters (backend's Pagination::MAX_PER_PAGE), so its name never
  // reaches clusterOptions; resolve it individually rather than showing the
  // raw id.
  const clusterIds = search.clusterIds ?? []
  const missingClusterIds = clusterIds.filter(
    (id) => !clusterOptions.some((option) => option.value === id),
  )
  const missingClusterQueries = useQueries({
    queries: missingClusterIds.map((id) => clusterQueries.detail(id)),
  })
  const missingClusterNames = new Map(
    missingClusterIds
      .map((id, index) => [id, missingClusterQueries[index]?.data?.name] as const)
      .filter((entry): entry is [string, string] => entry[1] !== undefined),
  )
  // 'any' / 'none' answer "is this tree in a cluster at all", not a narrowing
  // of the cluster list, so they sit ahead of the real clusters.
  const clusterDropdownOptions = [
    { value: 'any', label: t('list.clusterOptionAny') },
    { value: 'none', label: t('list.clusterOptionNone') },
    ...clusterOptions,
  ]
  const years = search.plantingYears ?? []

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
      id: 'cluster',
      label: t('list.filterCluster'),
      icon: FolderClosed,
      options: clusterDropdownOptions,
      value:
        search.hasCluster === true ? ['any'] : search.hasCluster === false ? ['none'] : clusterIds,
      onChange: (values) => {
        const last = values[values.length - 1]
        if (last === 'any') {
          setClusterAssignment({ hasCluster: true })
        } else if (last === 'none') {
          setClusterAssignment({ hasCluster: false })
        } else {
          setClusterAssignment({
            clusterIds: values.filter((value) => value !== 'any' && value !== 'none'),
          })
        }
      },
      chipLabel: (value) =>
        clusterDropdownOptions.find((option) => option.value === value)?.label ??
        missingClusterNames.get(value) ??
        t('list.clusterUnknown'),
    },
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
  ]

  const sortOptions: { value: ListTreesSortEnum; label: string }[] = [
    { value: ListTreesSortEnum.Number, label: t('list.sortNumber') },
    { value: ListTreesSortEnum.Species, label: t('list.sortSpecies') },
    { value: ListTreesSortEnum.Status, label: t('list.sortStatus') },
    { value: ListTreesSortEnum.PlantingYear, label: t('list.sortPlantingYear') },
    { value: ListTreesSortEnum.LastWatered, label: t('list.sortLastWatered') },
    { value: ListTreesSortEnum.Cluster, label: t('list.sortCluster') },
  ]

  const sort = (
    <ListSortMenu
      options={sortOptions}
      field={search.sort ?? ListTreesSortEnum.Number}
      direction={search.order ?? 'asc'}
      onChange={setSort}
    />
  )

  return { filters, sort }
}
