import { describe, it, expect, vi, beforeEach } from 'vitest'
import { render, screen, fireEvent } from '@testing-library/react'
import { useTranslation } from 'react-i18next'
import { VehicleStatus, ListVehiclesArchiveEnum } from '@green-ecolution/backend-client'

const { searchMock, setQuery, setSort, setFilter, setArchive, resetFilters } = vi.hoisted(() => {
  const searchMock: { current: Record<string, unknown> } = { current: {} }
  return {
    searchMock,
    setQuery: vi.fn(),
    setSort: vi.fn(),
    setFilter: vi.fn(),
    setArchive: vi.fn(),
    resetFilters: vi.fn(),
  }
})

vi.mock('./useVehicleListSearch', async () => {
  const actual =
    await vi.importActual<typeof import('./useVehicleListSearch')>('./useVehicleListSearch')
  return {
    ...actual,
    useVehicleListSearch: () => ({
      search: searchMock.current,
      setQuery,
      setSort,
      setFilter,
      setArchive,
      resetFilters,
    }),
  }
})

vi.mock('@/modules/capacities', async (importOriginal) => {
  const { probeCapacity } = await import('@green-ecolution/module-kit/testing/probeManifest')
  return {
    ...(await importOriginal<typeof import('@/modules/capacities')>()),
    useCapacityKinds: () => [probeCapacity('liquid'), probeCapacity('bulk')],
  }
})

const { useVehicleListFilters } = await import('./useVehicleListFilters')
const { default: ListPage } =
  await import('@green-ecolution/module-kit/components/general/list/ListPage')

const Harness = ({ filtered, total }: { filtered: number; total?: number }) => {
  const { t } = useTranslation('vehicle')
  const { filters, sort } = useVehicleListFilters()
  return (
    <ListPage
      title="Fahrzeuge"
      description=""
      search={{ value: '', onChange: setQuery, label: 'Suche', placeholder: 'Suche' }}
      filters={filters}
      sort={sort}
      onReset={resetFilters}
      page={{
        data: [],
        pagination: {
          currentPage: 1,
          perPage: 25,
          totalPages: 1,
          totalRecords: filtered,
          totalUnfiltered: total,
        },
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

const renderToolbar = (props: { filteredRecords?: number; totalRecords?: number } = {}) =>
  render(<Harness filtered={props.filteredRecords ?? 0} total={props.totalRecords} />)

describe('useVehicleListFilters', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    searchMock.current = {}
  })

  it('offers one sort entry per offered capacity kind', () => {
    searchMock.current = { sort: 'capacity', capacityKind: 'bulk' }
    renderToolbar()

    fireEvent.pointerDown(screen.getByRole('button', { name: /Schüttgutraum/ }), {
      button: 0,
      ctrlKey: false,
    })
    fireEvent.click(screen.getByRole('menuitemradio', { name: 'Flüssigkeitstank' }))

    expect(setSort).toHaveBeenCalledExactlyOnceWith('capacity:liquid', 'asc')
  })

  it('picking a status option calls setFilter with the selected statuses', () => {
    renderToolbar()

    fireEvent.click(screen.getByRole('button', { name: /^Status/ }))
    fireEvent.click(screen.getByRole('option', { name: 'Verfügbar' }))

    expect(setFilter).toHaveBeenCalledExactlyOnceWith('statuses', [VehicleStatus.Available])
  })

  it('picking a second archive option replaces the first instead of adding to it', () => {
    searchMock.current = { archive: ListVehiclesArchiveEnum.Include }
    renderToolbar()

    fireEvent.click(screen.getByRole('button', { name: /^Archiv/ }))
    fireEvent.click(screen.getByRole('option', { name: 'Nur archivierte' }))

    expect(setArchive).toHaveBeenCalledExactlyOnceWith(ListVehiclesArchiveEnum.Only)
  })

  it('shows the "X von Y" count when the numbers differ, even with no chips set', () => {
    renderToolbar({ filteredRecords: 10, totalRecords: 12 })

    expect(screen.getByText('10 von 12 Fahrzeugen')).toBeInTheDocument()
  })

  it('shows the plain count when nothing is filtered and the numbers agree', () => {
    renderToolbar({ filteredRecords: 12, totalRecords: 12 })

    expect(screen.getByText('12 Fahrzeuge')).toBeInTheDocument()
  })
})
