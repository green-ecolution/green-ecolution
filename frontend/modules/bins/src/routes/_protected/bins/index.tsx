import { keepPreviousData, useQuery } from '@tanstack/react-query'
import { createFileRoute, getRouteApi } from '@tanstack/react-router'
import { Plus } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { z } from 'zod'
import ListPage from '@green-ecolution/module-kit/components/general/list/ListPage'
import { useListSearch } from '@green-ecolution/module-kit/components/general/list/useListSearch'
import ButtonLink from '@green-ecolution/module-kit/components/general/links/ButtonLink'
import { useContributedFilters } from '@green-ecolution/module-kit/components/general/objects/useContributedFilters'
import { useContributedStates } from '@green-ecolution/module-kit/components/general/objects/useContributedStates'
import { Can } from '@green-ecolution/module-kit/lib/auth/Can'
import { listRoute } from '@green-ecolution/module-kit/lib/entityRoutes'
import { listFilterValue } from '@green-ecolution/module-kit/lib/targets'
import { binQueries } from '../../../api/queries'
import BinCard from '../../../components/BinCard'
import { BIN_KIND, BINS } from '../../../lib/targets'

export const PER_PAGE = 25

// Loose: the filters tasks contribute arrive as `<task>.<name>` keys the schema cannot know.
const binSearchSchema = z.looseObject({
  page: z.number().int().min(1).catch(1),
  q: z.string().optional().catch(undefined),
})

type BinSearch = z.infer<typeof binSearchSchema>

const object = { module: BINS, kind: BIN_KIND }

const listParams = (search: BinSearch, filters: Record<string, string[]> = {}) => ({
  page: search.page,
  perPage: PER_PAGE,
  number: search.q,
  filters,
})

// The loader has no manifests at hand, so it prefetches with every filter key the URL carries.
const urlFilters = (search: BinSearch) => {
  const filters: Record<string, string[]> = {}
  for (const key of Object.keys(search).filter((candidate) => candidate.includes('.'))) {
    const values = listFilterValue(search, key)
    if (values.length > 0) filters[key] = values
  }
  return filters
}

// getRouteApi instead of Route: the component is part of Route's own type.
const routeApi = getRouteApi('/_protected/bins/')

function Bins() {
  const { t } = useTranslation('bins')
  const { search, patch, setQuery } = useListSearch<BinSearch>(routeApi)
  const { specs, params } = useContributedFilters(object, search, (param, values) =>
    patch({ [param]: values.length > 0 ? values : undefined }),
  )
  const {
    data: binsRes,
    isPlaceholderData,
    error,
  } = useQuery({
    ...binQueries.list(listParams(search, params)),
    placeholderData: keepPreviousData,
  })
  const states = useContributedStates(
    object,
    (binsRes?.data ?? []).map(({ id }) => id),
  )
  if (error) throw error

  return (
    <ListPage
      title={t('list.title')}
      description={t('list.description')}
      action={
        <Can permission={['waste_bin:create']}>
          <ButtonLink icon={Plus} label={t('list.createButton')} link={{ to: '/bins/new' }} />
        </Can>
      }
      search={{
        value: search.q ?? '',
        onChange: setQuery,
        label: t('list.searchLabel'),
        placeholder: t('list.searchPlaceholder'),
      }}
      filters={specs}
      onReset={() =>
        patch({ q: undefined, ...Object.fromEntries(specs.map(({ id }) => [id, undefined])) })
      }
      page={binsRes}
      isPlaceholderData={isPlaceholderData}
      getKey={(bin) => bin.id}
      renderItem={(bin) => <BinCard bin={bin} query={search.q ?? ''} states={states} />}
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

export const Route = createFileRoute('/_protected/bins/')({
  component: Bins,
  ...listRoute({
    validateSearch: binSearchSchema,
    query: (search) => binQueries.list(listParams(search, urlFilters(search))),
    label: 'binQueries.list',
    pending: { key: 'bins:list.loadingLabel' },
  }),
})
