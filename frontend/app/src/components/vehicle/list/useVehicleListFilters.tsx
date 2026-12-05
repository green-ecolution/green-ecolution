import { Archive } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import {
  DrivingLicense,
  ListVehiclesArchiveEnum,
  ListVehiclesSortEnum,
  VehicleStatus,
  VehicleType,
} from '@green-ecolution/backend-client'
import ListSortMenu from '@green-ecolution/module-kit/components/general/list/ListSortMenu'
import type { ListFilterSpec } from '@green-ecolution/module-kit/components/general/list/listFilters'
import { useVehicleStatusDetails } from '@/hooks/details/useDetailsForVehicleStatus'
import { useVehicleTypeLabel } from '@/hooks/details/useDetailsForVehicleType'
import { useCapacityKinds } from '@/modules/capacities'
import { capacitySortOption, sortOptionOf, useVehicleListSearch } from './useVehicleListSearch'

export const useVehicleListFilters = () => {
  const { t, i18n } = useTranslation('vehicle')
  const capacities = useCapacityKinds(undefined)
  const { search, setSort, setFilter, setArchive } = useVehicleListSearch()
  const getVehicleStatusDetails = useVehicleStatusDetails()
  const getVehicleTypeLabel = useVehicleTypeLabel()

  const sortOptions: { value: string; label: string }[] = [
    { value: ListVehiclesSortEnum.NumberPlate, label: t('list.sortNumberPlate') },
    ...capacities.map(({ kind, texts }) => ({
      value: capacitySortOption(kind),
      label: i18n.t(texts.vehicleField),
    })),
    { value: ListVehiclesSortEnum.Model, label: t('list.sortModel') },
    { value: ListVehiclesSortEnum.Type, label: t('list.sortType') },
  ]

  const filters: ListFilterSpec[] = [
    {
      id: 'status',
      label: t('list.filterStatus'),
      options: Object.values(VehicleStatus).map((status) => ({
        value: status,
        label: getVehicleStatusDetails(status).label,
      })),
      value: search.statuses ?? [],
      onChange: (values) => setFilter('statuses', values),
    },
    {
      id: 'type',
      label: t('list.filterType'),
      options: Object.values(VehicleType).map((type) => ({
        value: type,
        label: getVehicleTypeLabel(type),
      })),
      value: search.types ?? [],
      onChange: (values) => setFilter('types', values),
    },
    {
      id: 'driving-license',
      label: t('list.filterDrivingLicense'),
      options: Object.values(DrivingLicense).map((license) => ({
        value: license,
        label: license,
      })),
      value: search.drivingLicenses ?? [],
      onChange: (values) => setFilter('drivingLicenses', values),
    },
    {
      id: 'archive',
      label: t('list.filterArchive'),
      mode: 'single',
      icon: Archive,
      options: [
        { value: ListVehiclesArchiveEnum.Include, label: t('list.archiveInclude') },
        { value: ListVehiclesArchiveEnum.Only, label: t('list.archiveOnly') },
      ],
      value: search.archive ? [search.archive] : [],
      onChange: (values) => setArchive(values[0] as ListVehiclesArchiveEnum | undefined),
    },
  ]

  const sort = (
    <ListSortMenu
      options={sortOptions}
      field={sortOptionOf(search)}
      direction={search.order ?? 'asc'}
      onChange={setSort}
    />
  )

  return { filters, sort }
}
