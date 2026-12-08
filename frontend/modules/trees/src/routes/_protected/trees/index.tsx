import { ListTreesOrderEnum } from '@green-ecolution/backend-client'
import { useQuery, keepPreviousData, type QueryClient } from '@tanstack/react-query'
import { createFileRoute } from '@tanstack/react-router'
import { useTranslation } from 'react-i18next'
import { Plus } from 'lucide-react'
import { z } from 'zod'
import ButtonLink from '@green-ecolution/module-kit/components/general/links/ButtonLink'
import ListPage from '@green-ecolution/module-kit/components/general/list/ListPage'
import { contributedFilterParams } from '@green-ecolution/module-kit/components/general/objects/useContributedFilters'
import { effectiveSort } from '@green-ecolution/module-kit/components/general/objects/useContributedSorts'
import { useContributedStates } from '@green-ecolution/module-kit/components/general/objects/useContributedStates'
import { modulesQuery } from '@green-ecolution/module-kit/api/queries'
import { listRoute } from '@green-ecolution/module-kit/lib/entityRoutes'
import { prefetch } from '@green-ecolution/module-kit/lib/router'
import { Can } from '@green-ecolution/module-kit/lib/auth/Can'
import TreeCard from '../../../components/TreeCard'
import { OWN_SORTS, useTreeListFilters } from '../../../components/tree/list/useTreeListFilters'
import { useTreeListSearch } from '../../../components/tree/list/useTreeListSearch'
import { treeQueries } from '../../../api/queries'
import { filterSearchSchema } from '../../../lib/filterSearchSchema'
import { treeObject } from '../../../lib/targets'

export const PER_PAGE = 25

// Loose: the filters and sorts tasks contribute arrive as `<task>.<name>` keys the schema cannot know.
export const treeFilterSchema = z.looseObject({
  ...filterSearchSchema.shape,
  page: z.number().int().min(1).catch(1),
  q: z.string().optional().catch(undefined),
  sort: z.string().optional().catch(undefined),
  order: z.enum(ListTreesOrderEnum).optional().catch(undefined),
})

type TreeSearch = z.infer<typeof treeFilterSchema>

const listParams = (
  search: TreeSearch,
  filters: Record<string, string[]>,
  sort: string | undefined,
) => ({
  page: search.page,
  perPage: PER_PAGE,
  q: search.q,
  hasSensor: search.hasSensor,
  plantingYear: search.plantingYears,
  sort,
  order: search.order,
  filters,
})

const listQuery = (search: TreeSearch, queryClient: QueryClient) =>
  treeQueries.list(
    listParams(
      search,
      contributedFilterParams(queryClient, treeObject, search),
      effectiveSort(queryClient, treeObject, OWN_SORTS, search.sort),
    ),
  )

function Trees() {
  const { t } = useTranslation('trees')
  const { search, setQuery } = useTreeListSearch()
  const { filters, customFilters, params, sort, sortField, reset } = useTreeListFilters()
  const {
    data: treesRes,
    isPlaceholderData,
    error,
  } = useQuery({
    ...treeQueries.list(listParams(search, params, sortField)),
    placeholderData: keepPreviousData,
  })
  const states = useContributedStates(
    treeObject,
    (treesRes?.data ?? []).map(({ id }) => id),
  )
  if (error) throw error

  return (
    <ListPage
      title={t('list.title')}
      description={t('list.description')}
      action={
        <Can permission={['tree:create']}>
          <ButtonLink icon={Plus} label={t('list.createButton')} link={{ to: '/map/trees/new' }} />
        </Can>
      }
      search={{
        value: search.q ?? '',
        onChange: setQuery,
        label: t('list.searchLabel'),
        placeholder: t('list.searchPlaceholder'),
      }}
      filters={filters}
      customFilters={customFilters}
      sort={sort}
      onReset={reset}
      page={treesRes}
      isPlaceholderData={isPlaceholderData}
      getKey={(tree) => tree.id}
      renderItem={(tree) => <TreeCard tree={tree} states={states} query={search.q ?? ''} />}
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

const listRouteOptions = listRoute({
  validateSearch: treeFilterSchema,
  query: listQuery,
  label: 'treeQueries.list',
  pending: { key: 'trees:list.loadingLabel' },
})

export const Route = createFileRoute('/_protected/trees/')({
  component: Trees,
  ...listRouteOptions,
  // The task sorts and filters read the cached modules, which a cold start has not loaded yet.
  loader: async ({ deps, context: { queryClient } }) => {
    await queryClient.ensureQueryData(modulesQuery()).catch(() => undefined)
    prefetch(queryClient, listQuery(deps, queryClient), 'treeQueries.list')
  },
})
