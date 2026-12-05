import { ListTreesOrderEnum, ListTreesSortEnum } from '@green-ecolution/backend-client'
import { useQuery, keepPreviousData } from '@tanstack/react-query'
import { createFileRoute } from '@tanstack/react-router'
import { useTranslation } from 'react-i18next'
import ButtonLink from '@green-ecolution/module-kit/components/general/links/ButtonLink'
import { Plus } from 'lucide-react'
import TreeCard from '../../../components/general/cards/TreeCard'
import { z } from 'zod'
import ListPage from '@green-ecolution/module-kit/components/general/list/ListPage'
import { useTreeListFilters } from '../../../components/tree/list/useTreeListFilters'
import { useTreeListSearch } from '../../../components/tree/list/useTreeListSearch'
import { treeQueries } from '../../../api/queries'
import { filterSearchSchema } from '../../../lib/filterSearchSchema'
import { pendingLoading, prefetch } from '@green-ecolution/module-kit/lib/router'
import { Can } from '@green-ecolution/module-kit/lib/auth/Can'

export const PER_PAGE = 25

export const treeFilterSchema = filterSearchSchema
  .pick({
    wateringStatuses: true,
    hasCluster: true,
    hasSensor: true,
    clusterIds: true,
    plantingYears: true,
  })
  .extend({
    page: z.number().int().min(1).catch(1),
    q: z.string().optional().catch(undefined),
    sort: z.enum(ListTreesSortEnum).optional().catch(undefined),
    order: z.enum(ListTreesOrderEnum).optional().catch(undefined),
  })

const listParams = (search: z.infer<typeof treeFilterSchema>) => ({
  page: search.page,
  perPage: PER_PAGE,
  q: search.q,
  wateringStatus: search.wateringStatuses,
  hasCluster: search.hasCluster,
  hasSensor: search.hasSensor,
  clusterId: search.clusterIds,
  plantingYear: search.plantingYears,
  sort: search.sort,
  order: search.order,
})

function Trees() {
  const { t } = useTranslation('tree')
  const { search, setQuery, resetFilters } = useTreeListSearch()
  const { filters, sort } = useTreeListFilters()
  const {
    data: treesRes,
    isPlaceholderData,
    error,
  } = useQuery({
    ...treeQueries.list(listParams(search)),
    placeholderData: keepPreviousData,
  })
  if (error) throw error

  return (
    <ListPage
      title={t('list.title')}
      description={t('list.description')}
      action={
        <Can permission={['tree:create']}>
          <ButtonLink icon={Plus} label={t('list.createButton')} link={{ to: '/map/tree/new' }} />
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
      page={treesRes}
      isPlaceholderData={isPlaceholderData}
      getKey={(tree) => tree.id}
      renderItem={(tree) => <TreeCard tree={tree} query={search.q ?? ''} />}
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

export const Route = createFileRoute('/_protected/trees/')({
  component: Trees,
  validateSearch: treeFilterSchema,
  pendingComponent: pendingLoading({ key: 'tree:list.loadingLabel' }),
  loaderDeps: ({ search }) => ({
    page: search.page,
    q: search.q,
    wateringStatuses: search.wateringStatuses,
    hasCluster: search.hasCluster,
    hasSensor: search.hasSensor,
    clusterIds: search.clusterIds,
    plantingYears: search.plantingYears,
    sort: search.sort,
    order: search.order,
  }),
  loader: ({ deps, context: { queryClient } }) => {
    prefetch(queryClient, treeQueries.list(listParams(deps)), 'treeQueries.list')
  },
})
