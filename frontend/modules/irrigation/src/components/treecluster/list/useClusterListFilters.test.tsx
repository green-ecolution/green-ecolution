import { describe, it, expect, vi, beforeEach } from 'vitest'
import { render, screen, fireEvent } from '@testing-library/react'
import { useTranslation } from 'react-i18next'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { WateringStatus } from '@green-ecolution/backend-client'

const { searchMock, setQuery, setSort, setFilter, resetFilters } = vi.hoisted(() => {
  const searchMock: { current: Record<string, unknown> } = { current: {} }
  return {
    searchMock,
    setQuery: vi.fn(),
    setSort: vi.fn(),
    setFilter: vi.fn(),
    resetFilters: vi.fn(),
  }
})

vi.mock('./useClusterListSearch', async () => {
  const actual =
    await vi.importActual<typeof import('./useClusterListSearch')>('./useClusterListSearch')
  return {
    ...actual,
    useClusterListSearch: () => ({
      search: searchMock.current,
      setQuery,
      setSort,
      setFilter,
      resetFilters,
    }),
  }
})

vi.mock('@green-ecolution/module-kit/api/queries', async () => {
  const actual = await vi.importActual<typeof import('@green-ecolution/module-kit/api/queries')>(
    '@green-ecolution/module-kit/api/queries',
  )
  return {
    ...actual,
    regionsQuery: () => ({
      queryKey: ['regions-toolbar-test'],
      queryFn: () =>
        Promise.resolve({
          data: [{ id: 'region-1', name: 'Nordstadt' }],
        }),
    }),
  }
})

const { useClusterListFilters } = await import('./useClusterListFilters')
const { default: ListPage } =
  await import('@green-ecolution/module-kit/components/general/list/ListPage')

const Harness = () => {
  const { t } = useTranslation('treecluster')
  const { filters, sort } = useClusterListFilters()
  return (
    <ListPage
      title="Gruppen"
      description=""
      search={{ value: '', onChange: setQuery, label: 'Suche', placeholder: 'Suche' }}
      filters={filters}
      sort={sort}
      onReset={resetFilters}
      page={{
        data: [],
        pagination: { currentPage: 1, perPage: 25, totalPages: 1, totalRecords: 0 },
      }}
      isPlaceholderData={false}
      getKey={(item: { id: string }) => item.id}
      renderItem={() => null}
      texts={{
        loading: '',
        empty: '',
        emptyFiltered: '',
        emptyFilteredAction: '',
        filterNoOptions: t('list.filterNoOptions'),
        resultCount: (count) => t('list.resultCount', { count }),
        resultCountFiltered: (filtered, total) =>
          t('list.resultCountFiltered', { filtered, total }),
      }}
    />
  )
}

const renderToolbar = () => {
  const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } })
  return render(
    <QueryClientProvider client={queryClient}>
      <Harness />
    </QueryClientProvider>,
  )
}

describe('useClusterListFilters', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    searchMock.current = {}
  })

  it('picking a status option calls setFilter with the selected statuses', () => {
    renderToolbar()

    fireEvent.click(screen.getByRole('button', { name: /^Status/ }))
    fireEvent.click(screen.getByRole('option', { name: 'In Ordnung' }))

    expect(setFilter).toHaveBeenCalledExactlyOnceWith('wateringStatuses', [WateringStatus.Good])
  })

  it('removing an active status chip calls setFilter without that status', () => {
    searchMock.current = { wateringStatuses: [WateringStatus.Good] }
    renderToolbar()

    fireEvent.click(screen.getByRole('button', { name: 'Filter In Ordnung entfernen' }))

    expect(setFilter).toHaveBeenCalledExactlyOnceWith('wateringStatuses', [])
  })
})
