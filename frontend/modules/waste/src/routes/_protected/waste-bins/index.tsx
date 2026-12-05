import { keepPreviousData, useQuery } from '@tanstack/react-query'
import { createFileRoute, getRouteApi } from '@tanstack/react-router'
import { Plus } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { z } from 'zod'
import { FillStateDto } from '@green-ecolution/backend-client'
import ListPage from '@green-ecolution/module-kit/components/general/list/ListPage'
import { useListSearch } from '@green-ecolution/module-kit/components/general/list/useListSearch'
import ButtonLink from '@green-ecolution/module-kit/components/general/links/ButtonLink'
import { Can } from '@green-ecolution/module-kit/lib/auth/Can'
import { pendingLoading, prefetch } from '@green-ecolution/module-kit/lib/router'
import { wasteBinQueries } from '../../../api/queries'
import WasteBinCard from '../../../components/WasteBinCard'

export const PER_PAGE = 25

const FILL_STATES = Object.values(FillStateDto)

const wasteBinSearchSchema = z.object({
  page: z.number().int().min(1).catch(1),
  q: z.string().optional().catch(undefined),
  fillState: z.enum(FillStateDto).optional().catch(undefined),
})

type WasteBinSearch = z.infer<typeof wasteBinSearchSchema>

const listParams = (search: WasteBinSearch) => ({
  page: search.page,
  perPage: PER_PAGE,
  number: search.q,
  fillState: search.fillState,
})

// getRouteApi instead of Route: the component is part of Route's own type.
const routeApi = getRouteApi('/_protected/waste-bins/')

function WasteBins() {
  const { t } = useTranslation('waste')
  const { search, patch, setQuery } = useListSearch<WasteBinSearch>(routeApi)
  const {
    data: binsRes,
    isPlaceholderData,
    error,
  } = useQuery({
    ...wasteBinQueries.list(listParams(search)),
    placeholderData: keepPreviousData,
  })
  if (error) throw error

  return (
    <ListPage
      title={t('list.title')}
      description={t('list.description')}
      action={
        <Can permission={['waste_bin:create']}>
          <ButtonLink icon={Plus} label={t('list.createButton')} link={{ to: '/waste-bins/new' }} />
        </Can>
      }
      search={{
        value: search.q ?? '',
        onChange: setQuery,
        label: t('list.searchLabel'),
        placeholder: t('list.searchPlaceholder'),
      }}
      filters={[
        {
          id: 'fill-state',
          label: t('list.filterFillState'),
          mode: 'single',
          options: FILL_STATES.map((state) => ({ value: state, label: t(`fillState.${state}`) })),
          value: search.fillState ? [search.fillState] : [],
          onChange: (values) => patch({ fillState: values[0] as FillStateDto | undefined }),
        },
      ]}
      onReset={() => patch({ q: undefined, fillState: undefined })}
      page={binsRes}
      isPlaceholderData={isPlaceholderData}
      getKey={(bin) => bin.id}
      renderItem={(bin) => <WasteBinCard bin={bin} query={search.q ?? ''} />}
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

export const Route = createFileRoute('/_protected/waste-bins/')({
  component: WasteBins,
  validateSearch: wasteBinSearchSchema,
  pendingComponent: pendingLoading({ key: 'waste:list.loadingLabel' }),
  loaderDeps: ({ search }) => ({ page: search.page, q: search.q, fillState: search.fillState }),
  loader: ({ deps, context: { queryClient } }) => {
    prefetch(queryClient, wasteBinQueries.list(listParams(deps)), 'wasteBinQueries.list')
  },
})
