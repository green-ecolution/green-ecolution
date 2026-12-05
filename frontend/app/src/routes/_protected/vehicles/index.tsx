import VehicleCard from '@/components/general/cards/VehicleCard'
import { useQuery, keepPreviousData } from '@tanstack/react-query'
import { createFileRoute } from '@tanstack/react-router'
import ButtonLink from '@green-ecolution/module-kit/components/general/links/ButtonLink'
import { Plus } from 'lucide-react'
import ListPage from '@green-ecolution/module-kit/components/general/list/ListPage'
import { z } from 'zod'
import { useTranslation } from 'react-i18next'
import { vehicleQueries } from '@green-ecolution/module-kit/api/queries'
import {
  DrivingLicense,
  ListVehiclesArchiveEnum,
  ListVehiclesOrderEnum,
  ListVehiclesSortEnum,
  VehicleStatus,
  VehicleType,
} from '@green-ecolution/backend-client'
import { useVehicleListFilters } from '@/components/vehicle/list/useVehicleListFilters'
import { useVehicleListSearch } from '@/components/vehicle/list/useVehicleListSearch'
import { pendingLoading, prefetch } from '@green-ecolution/module-kit/lib/router'
import { Can } from '@green-ecolution/module-kit/lib/auth/Can'

export const PER_PAGE = 25

export const vehicleFilterSchema = z.object({
  page: z.number().int().min(1).catch(1),
  q: z.string().optional().catch(undefined),
  statuses: z.array(z.enum(VehicleStatus)).optional().catch(undefined),
  types: z.array(z.enum(VehicleType)).optional().catch(undefined),
  drivingLicenses: z.array(z.enum(DrivingLicense)).optional().catch(undefined),
  archive: z.enum(ListVehiclesArchiveEnum).optional().catch(undefined),
  sort: z.enum(ListVehiclesSortEnum).optional().catch(undefined),
  capacityKind: z.string().optional().catch(undefined),
  order: z.enum(ListVehiclesOrderEnum).optional().catch(undefined),
})

const listParams = (search: z.infer<typeof vehicleFilterSchema>) => ({
  page: search.page,
  perPage: PER_PAGE,
  q: search.q,
  status: search.statuses,
  type: search.types,
  drivingLicense: search.drivingLicenses,
  archive: search.archive,
  sort: search.sort,
  capacityKind: search.capacityKind,
  order: search.order,
})

function Vehicles() {
  const { t } = useTranslation('vehicle')
  const { search, setQuery, resetFilters } = useVehicleListSearch()
  const { filters, sort } = useVehicleListFilters()
  const {
    data: vehicleRes,
    isPlaceholderData,
    error,
  } = useQuery({
    ...vehicleQueries.list(listParams(search)),
    placeholderData: keepPreviousData,
  })
  if (error) throw error

  return (
    <ListPage
      title={t('list.title')}
      description={t('list.description')}
      action={
        <Can permission={['vehicle:create']}>
          <ButtonLink icon={Plus} label={t('list.createButton')} link={{ to: '/vehicles/new' }} />
        </Can>
      }
      search={{
        value: search.q ?? '',
        onChange: setQuery,
        label: t('list.searchLabel'),
        placeholder: t('list.searchPlaceholder'),
      }}
      filters={filters}
      sort={sort}
      onReset={resetFilters}
      page={vehicleRes}
      isPlaceholderData={isPlaceholderData}
      getKey={(vehicle) => vehicle.id}
      renderItem={(vehicle) => <VehicleCard vehicle={vehicle} query={search.q ?? ''} />}
      texts={{
        loading: t('list.loadingLabel'),
        empty: t('list.emptyMessage'),
        emptyFiltered: t('list.emptyFilteredMessage'),
        emptyFilteredAction: t('list.emptyFilteredAction'),
        filterNoOptions: t('list.filterNoOptions'),
        resultCount: (count) => t('list.resultCount', { count }),
        resultCountFiltered: (filtered, total) =>
          t('list.resultCountFiltered', { filtered, total }),
      }}
    />
  )
}

export const Route = createFileRoute('/_protected/vehicles/')({
  component: Vehicles,
  validateSearch: vehicleFilterSchema,
  pendingComponent: pendingLoading({ key: 'vehicle:list.loadingLabel' }),
  loaderDeps: ({ search }) => ({
    page: search.page,
    q: search.q,
    statuses: search.statuses,
    types: search.types,
    drivingLicenses: search.drivingLicenses,
    archive: search.archive,
    sort: search.sort,
    capacityKind: search.capacityKind,
    order: search.order,
  }),
  loader: ({ deps, context: { queryClient } }) => {
    prefetch(queryClient, vehicleQueries.list(listParams(deps)), 'vehicleQueries.list')
  },
})
