import { createFileRoute } from '@tanstack/react-router'
import { useQuery, useSuspenseQuery, keepPreviousData } from '@tanstack/react-query'
import { useTranslation } from 'react-i18next'
import ButtonLink from '@green-ecolution/module-kit/components/general/links/ButtonLink'
import { Plus } from 'lucide-react'
import ListPage from '@green-ecolution/module-kit/components/general/list/ListPage'
import TreeclusterCard from '../../../../components/general/cards/TreeclusterCard'
import ClusterCard from '../../../../components/treecluster/ClusterCard'
import { useClusterListFilters } from '../../../../components/treecluster/list/useClusterListFilters'
import {
  DEFAULT_CLUSTER_SORT,
  useClusterListSearch,
} from '../../../../components/treecluster/list/useClusterListSearch'
import ClusterViewToggle from '../../../../components/treecluster/ClusterViewToggle'
import { z } from 'zod'
import { ListClustersSortEnum, ListClustersOrderEnum } from '@green-ecolution/backend-client'
import { regionsQuery } from '@green-ecolution/module-kit/api/queries'
import { clusterQueries } from '../../../../api/queries'
import { ListCardHeader } from '@green-ecolution/ui'
import { filterSearchSchema } from '../../../../lib/filterSearchSchema'
import { pendingLoading, prefetch } from '@green-ecolution/module-kit/lib/router'
import { SoilCondition } from '@green-ecolution/module-kit/api/backendApi'
import { Can } from '@green-ecolution/module-kit/lib/auth/Can'

export const PER_PAGE = 25

export const treeclusterFilterSchema = filterSearchSchema
  .pick({ wateringStatuses: true, regions: true })
  .extend({
    page: z.number().int().min(1).catch(1),
    q: z.string().optional().catch(undefined),
    sort: z.enum(ListClustersSortEnum).optional().catch(undefined),
    order: z.enum(ListClustersOrderEnum).optional().catch(undefined),
    soil: z.array(z.string()).optional().catch(undefined),
    view: z.enum(['cards', 'table']).optional().catch(undefined),
  })

const listParams = (search: z.infer<typeof treeclusterFilterSchema>) => ({
  page: search.page,
  perPage: PER_PAGE,
  wateringStatus: search.wateringStatuses,
  region: search.regions,
  query: search.q,
  sort: search.sort ?? DEFAULT_CLUSTER_SORT,
  order: search.order,
  soilCondition: search.soil as SoilCondition[] | undefined,
})

function Treecluster() {
  const { t } = useTranslation('treecluster')
  const { search, setQuery, resetFilters } = useClusterListSearch()
  const { filters, sort } = useClusterListFilters()
  const { view = 'cards' } = search
  const {
    data: clustersRes,
    isPlaceholderData,
    error,
  } = useQuery({
    ...clusterQueries.list(listParams(search)),
    placeholderData: keepPreviousData,
  })
  const { data: stats } = useSuspenseQuery(clusterQueries.statistics())
  if (error) throw error

  return (
    <ListPage
      title={t('list.title')}
      meta={t('list.statsLabel', { total: stats.total, trees: stats.trees })}
      description={t('list.description')}
      action={
        <>
          <ClusterViewToggle />
          <Can permission={['tree_cluster:create']}>
            <ButtonLink
              icon={Plus}
              label={t('list.createButton')}
              link={{ to: '/map/irrigation/clusters/new' }}
            />
          </Can>
        </>
      }
      search={{
        value: search.q ?? '',
        onChange: setQuery,
        label: t('list.searchLabel'),
        placeholder: t('list.searchPlaceholder'),
      }}
      filters={filters}
      sort={sort}
      layout={view === 'table' ? 'list' : 'grid'}
      listHeader={
        view === 'table' ? (
          <ListCardHeader columns="1fr 2fr 1.5fr 1fr">
            <p>{t('list.columnStatus')}</p>
            <p>{t('list.columnName')}</p>
            <p>{t('list.columnLocation')}</p>
            <p>{t('list.columnTreeCount')}</p>
          </ListCardHeader>
        ) : undefined
      }
      unfilteredResultLabel={false}
      onReset={resetFilters}
      page={clustersRes}
      isPlaceholderData={isPlaceholderData}
      getKey={(cluster) => cluster.id}
      renderItem={(cluster) =>
        view === 'table' ? (
          <TreeclusterCard treecluster={cluster} />
        ) : (
          <ClusterCard treecluster={cluster} />
        )
      }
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

export const Route = createFileRoute('/_protected/irrigation/clusters/')({
  component: Treecluster,
  validateSearch: treeclusterFilterSchema,
  pendingComponent: pendingLoading({ key: 'treecluster:list.loadingLabel' }),
  loaderDeps: ({ search }) => ({
    page: search.page,
    wateringStatuses: search.wateringStatuses,
    regions: search.regions,
    q: search.q,
    sort: search.sort,
    order: search.order,
    soil: search.soil,
  }),
  loader: ({ deps, context: { queryClient } }) => {
    prefetch(queryClient, clusterQueries.list(listParams(deps)), 'clusterQueries.list')
    prefetch(queryClient, clusterQueries.statistics(), 'clusterQueries.statistics')
    prefetch(queryClient, regionsQuery(), 'regionsQuery')
  },
})
