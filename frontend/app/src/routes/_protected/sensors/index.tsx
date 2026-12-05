import { modulesQuery, sensorQueries } from '@green-ecolution/module-kit/api/queries'
import { Badge, Tabs, TabsList, TabsTrigger } from '@green-ecolution/ui'
import ListPage from '@green-ecolution/module-kit/components/general/list/ListPage'
import ButtonLink from '@green-ecolution/module-kit/components/general/links/ButtonLink'
import SensorCard from '@/components/general/cards/SensorCard'
import { useSensorListFilters } from '@/components/sensor/list/useSensorListFilters'
import { useSensorListSearch } from '@/components/sensor/list/useSensorListSearch'
import { useSensorList } from '@/components/sensor/list/useSensorList'
import {
  ACTIVATED_STATUSES,
  legacyHasTreeRedirect,
  legacyPreparedRedirect,
  MODULE_FILTER_PARAMS,
  sensorListParams,
  sensorSearchParserFor,
  type SensorListSearch,
  type SensorListView,
} from '@green-ecolution/module-kit/components/sensor/list/sensorListView'
import { useQuery } from '@tanstack/react-query'
import { createFileRoute, redirect } from '@tanstack/react-router'
import { useTranslation } from 'react-i18next'
import { Zap } from 'lucide-react'
import { SensorStatus } from '@green-ecolution/backend-client'
import { pendingLoading, prefetch } from '@green-ecolution/module-kit/lib/router'
import { Can } from '@green-ecolution/module-kit/lib/auth/Can'
import {
  listFilterValue,
  sensorListFiltersOf,
  soleTargetKind,
  targetTextKey,
} from '@green-ecolution/module-kit/lib/targets'
import { activeManifestsFrom } from '@green-ecolution/module-kit/modules/activeModules'
import { moduleManifests } from '@green-ecolution/module-kit/modules/registry'
import { useActiveModules } from '@green-ecolution/module-kit/modules/useActiveModules'

// Every registered module's filter params, active or not: a shared link keeps
// them even before the active modules are known.
const parseSensorSearch = sensorSearchParserFor(moduleManifests)

const EMPTY_PAGINATION = { currentPage: 1, perPage: 1, totalPages: 1, totalRecords: 0 }

const viewTotalParams = (statuses: SensorStatus[]) => ({ page: 1, perPage: 1, status: statuses })

const useViewTotal = (statuses: SensorStatus[]) => {
  const { data } = useQuery(sensorQueries.list(viewTotalParams(statuses)))
  return data?.pagination?.totalRecords
}

function Sensors() {
  const { t, i18n } = useTranslation('sensor')
  const { search, setQuery, setView, resetFilters } = useSensorListSearch()
  const view = search.view ?? 'activated'
  const { manifests } = useActiveModules()
  const { filters, extraChips, customFilters, sort } = useSensorListFilters()
  const { result: sensorsRes, isPlaceholderData, error } = useSensorList(search)
  if (error) throw error

  const activatedTotal = useViewTotal(ACTIVATED_STATUSES)
  const preparedTotal = useViewTotal([SensorStatus.Prepared])

  const viewTabs: { value: SensorListView; label: string; total: number | undefined }[] = [
    { value: 'activated', label: t('list.viewActivated'), total: activatedTotal },
    { value: 'prepared', label: t('list.viewPrepared'), total: preparedTotal },
  ]

  return (
    <ListPage
      title={t('list.title')}
      description={t('list.description')}
      action={
        <Can permission={['sensor:create']}>
          <ButtonLink icon={Zap} label={t('list.activateButton')} link={{ to: '/sensors/new' }} />
        </Can>
      }
      beforeToolbar={
        <Tabs
          value={view}
          onValueChange={(value) => {
            if (value === 'activated' || value === 'prepared') setView(value)
          }}
        >
          <TabsList aria-label={t('list.viewsAriaLabel')}>
            {viewTabs.map((tab) => (
              <TabsTrigger key={tab.value} value={tab.value}>
                {tab.label}
                {tab.total !== undefined && <Badge variant="muted">{tab.total}</Badge>}
              </TabsTrigger>
            ))}
          </TabsList>
        </Tabs>
      }
      search={{
        value: search.q ?? '',
        onChange: setQuery,
        label: t('list.searchLabel'),
        placeholder: i18n.t(
          targetTextKey(
            soleTargetKind(manifests),
            'listSearchPlaceholder',
            'sensor:list.searchPlaceholder',
          ),
        ),
      }}
      filters={filters}
      extraChips={extraChips}
      customFilters={customFilters}
      sort={sort}
      onReset={resetFilters}
      page={
        sensorsRes && {
          data: sensorsRes.data,
          pagination: sensorsRes.pagination ?? EMPTY_PAGINATION,
        }
      }
      totalUnfiltered={view === 'prepared' ? preparedTotal : activatedTotal}
      isPlaceholderData={isPlaceholderData}
      getKey={(sensor) => sensor.id}
      renderItem={(sensor) => <SensorCard sensor={sensor} query={search.q ?? ''} />}
      texts={{
        loading: t('list.loadingLabel'),
        empty: view === 'prepared' ? t('list.emptyPreparedMessage') : t('list.emptyMessage'),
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

export const Route = createFileRoute('/_protected/sensors/')({
  component: Sensors,
  validateSearch: parseSensorSearch,
  beforeLoad: ({ search }) => {
    const withoutHasTree = legacyHasTreeRedirect(search)
    const legacy = legacyPreparedRedirect(withoutHasTree ?? search) ?? withoutHasTree
    if (legacy) throw redirect({ to: '/sensors', search: legacy, replace: true })
  },
  pendingComponent: pendingLoading({ key: 'sensor:list.loadingLabel' }),
  loaderDeps: ({ search }): SensorListSearch => ({
    page: search.page,
    view: search.view,
    q: search.q,
    statuses: search.statuses,
    modelIds: search.modelIds,
    dataHealth: search.dataHealth,
    attached: search.attached,
    sort: search.sort,
    order: search.order,
    ...Object.fromEntries(MODULE_FILTER_PARAMS.map((param) => [param, search[param]])),
  }),
  loader: async ({ deps, context: { queryClient } }) => {
    const modules = await queryClient.ensureQueryData(modulesQuery())
    const setFilters = sensorListFiltersOf(activeManifestsFrom(moduleManifests, modules))
      .map(({ filter }) => ({ filter, value: listFilterValue(deps, filter.param) }))
      .filter(({ value }) => value.length > 0)
    // The list waits for the sensor ids the target filters resolve to.
    if (setFilters.length > 0) {
      for (const { filter, value } of setFilters) {
        prefetch(queryClient, filter.sensorIds(value), `${filter.param} sensor ids`)
      }
      return
    }
    prefetch(queryClient, sensorQueries.list(sensorListParams(deps)), 'sensorQueries.list')
  },
})
