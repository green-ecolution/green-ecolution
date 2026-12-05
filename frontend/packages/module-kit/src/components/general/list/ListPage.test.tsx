import { describe, it, expect, vi } from 'vitest'
import { render, screen, fireEvent } from '@testing-library/react'
import type { Pagination } from '../../../api/backendApi'
import ListPage from './ListPage'
import type { ListFilterSpec } from './listFilters'

vi.mock('../Pagination', () => ({ default: () => <nav data-testid="pagination" /> }))

const texts = {
  loading: 'Lädt',
  empty: 'Leer',
  emptyFiltered: 'Nichts passt',
  emptyFilteredAction: 'Zurücksetzen',
  filterNoOptions: 'Keine Optionen',
  resultCount: (count: number) => `${count} Einträge`,
  resultCountFiltered: (filtered: number, total: number) => `${filtered} von ${total} Einträgen`,
}

interface Item {
  id: string
  name: string
}

const pagination = (over: Partial<Pagination> = {}): Pagination => ({
  currentPage: 1,
  perPage: 25,
  totalPages: 1,
  totalRecords: 2,
  ...over,
})

const items: Item[] = [
  { id: '1', name: 'Eins' },
  { id: '2', name: 'Zwei' },
]

const filter = (over: Partial<ListFilterSpec> = {}): ListFilterSpec => ({
  id: 'state',
  label: 'Status',
  options: [{ value: 'a', label: 'Alpha' }],
  value: [],
  onChange: vi.fn(),
  ...over,
})

const renderPage = (props: Partial<React.ComponentProps<typeof ListPage<Item>>> = {}) =>
  render(
    <ListPage<Item>
      title="Titel"
      description="Beschreibung"
      search={{ value: '', onChange: vi.fn(), label: 'Suchen', placeholder: 'Suche' }}
      onReset={vi.fn()}
      page={{ data: items, pagination: pagination() }}
      isPlaceholderData={false}
      getKey={(i) => i.id}
      renderItem={(i) => <span>{i.name}</span>}
      texts={texts}
      {...props}
    />,
  )

describe('ListPage', () => {
  it('shows the loading text without data', () => {
    renderPage({ page: undefined })
    expect(screen.getByText('Lädt')).toBeInTheDocument()
  })

  it('renders every item', () => {
    renderPage()
    expect(screen.getByText('Eins')).toBeInTheDocument()
    expect(screen.getByText('Zwei')).toBeInTheDocument()
    expect(screen.getByText('2 Einträge')).toBeInTheDocument()
  })

  it('shows a chip per filter value and clears it', () => {
    const onChange = vi.fn()
    renderPage({ filters: [filter({ value: ['a'], onChange })] })
    fireEvent.click(screen.getByRole('button', { name: 'Filter Alpha entfernen' }))
    expect(onChange).toHaveBeenCalledWith([])
  })

  it('lets chipLabel override the label', () => {
    renderPage({ filters: [filter({ value: ['a'], chipLabel: (v) => `Wert ${v}` })] })
    expect(screen.getByRole('button', { name: 'Filter Wert a entfernen' })).toBeInTheDocument()
  })

  it('offers a reset when a filter leaves no items', () => {
    const onReset = vi.fn()
    renderPage({
      filters: [filter({ value: ['a'] })],
      onReset,
      page: { data: [], pagination: pagination({ totalRecords: 0 }) },
    })
    expect(screen.getByText('Nichts passt')).toBeInTheDocument()
    fireEvent.click(screen.getByRole('button', { name: 'Zurücksetzen' }))
    expect(onReset).toHaveBeenCalledOnce()
  })

  it('shows the empty text without a filter', () => {
    renderPage({ page: { data: [], pagination: pagination({ totalRecords: 0 }) } })
    expect(screen.getByText('Leer')).toBeInTheDocument()
  })

  it('shows "X von Y" when counts differ without a filter', () => {
    renderPage({
      page: { data: items, pagination: pagination({ totalRecords: 2 }) },
      totalUnfiltered: 9,
    })
    expect(screen.getByText('2 von 9 Einträgen')).toBeInTheDocument()
  })

  it('shows a plain count while placeholder data is shown without a filter', () => {
    renderPage({
      page: { data: items, pagination: pagination({ totalRecords: 2 }) },
      totalUnfiltered: 9,
      isPlaceholderData: true,
    })
    expect(screen.queryByText(/ von /)).not.toBeInTheDocument()
  })

  it('shows "X von Y" for a filter that matches every record', () => {
    renderPage({
      filters: [filter({ value: ['a'] })],
      page: { data: items, pagination: pagination({ totalRecords: 2 }) },
      totalUnfiltered: 2,
    })
    expect(screen.getByText('2 von 2 Einträgen')).toBeInTheDocument()
  })

  it('shows "X von Y" for a search term with equal counts', () => {
    renderPage({
      search: { value: 'e', onChange: vi.fn(), label: 'Suchen', placeholder: 'Suche' },
      page: { data: items, pagination: pagination({ totalRecords: 2 }) },
      totalUnfiltered: 2,
    })
    expect(screen.getByText('2 von 2 Einträgen')).toBeInTheDocument()
  })

  it('shows the meta text under the title', () => {
    renderPage({ meta: '21 Gruppen' })
    expect(screen.getByText('21 Gruppen')).toBeInTheDocument()
  })

  it('passes the grid layout to the entity list', () => {
    const { container } = renderPage({ layout: 'grid' })
    expect(container.querySelector('ul.grid')).not.toBeNull()
  })

  it('shows the list header above the items but not when a filter matched nothing', () => {
    const { unmount } = renderPage({ listHeader: <p>Kopfzeile</p> })
    const header = screen.getByText('Kopfzeile')
    expect(header.compareDocumentPosition(screen.getByText('Eins'))).toBe(
      Node.DOCUMENT_POSITION_FOLLOWING,
    )
    unmount()
    renderPage({
      listHeader: <p>Kopfzeile</p>,
      filters: [filter({ value: ['a'] })],
      page: { data: [], pagination: pagination({ totalRecords: 0 }) },
    })
    expect(screen.queryByText('Kopfzeile')).not.toBeInTheDocument()
  })

  it('keeps the result label empty without a filter when unfilteredResultLabel is false', () => {
    const { unmount } = renderPage({
      unfilteredResultLabel: false,
      page: { data: items, pagination: pagination({ totalRecords: 2 }) },
      totalUnfiltered: 2,
    })
    expect(screen.queryByText(/Einträge/)).not.toBeInTheDocument()
    unmount()
    renderPage({
      unfilteredResultLabel: false,
      filters: [filter({ value: ['a'] })],
      page: { data: items, pagination: pagination({ totalRecords: 2 }) },
      totalUnfiltered: 5,
    })
    expect(screen.getByText('2 von 5 Einträgen')).toBeInTheDocument()
  })

  it('marks the body busy while placeholder data is shown', () => {
    const { container } = renderPage({ isPlaceholderData: true })
    expect(container.querySelector('[aria-busy="true"]')).not.toBeNull()
  })

  it('renders pagination only for several pages', () => {
    const { unmount } = renderPage()
    expect(screen.queryByTestId('pagination')).not.toBeInTheDocument()
    unmount()
    renderPage({ page: { data: items, pagination: pagination({ totalPages: 3 }) } })
    expect(screen.getByTestId('pagination')).toBeInTheDocument()
  })

  describe('customFilters', () => {
    const custom = (active: boolean) => [
      {
        id: 'probe',
        control: <button type="button">probe-control</button>,
        chips: <span>probe-chip</span>,
        active,
      },
    ]

    it('renders the control in the toolbar and the chips in the active row', () => {
      renderPage({ customFilters: custom(true) })
      expect(screen.getByRole('button', { name: 'probe-control' })).toBeInTheDocument()
      expect(screen.getByText('probe-chip')).toBeInTheDocument()
    })

    it('treats only an active custom filter as filtered', () => {
      const onReset = vi.fn()
      renderPage({
        customFilters: custom(true),
        onReset,
        page: { data: [], pagination: pagination({ totalRecords: 0 }) },
        totalUnfiltered: 4,
      })
      expect(screen.getByText('Nichts passt')).toBeInTheDocument()
      expect(screen.getByText('0 von 4 Einträgen')).toBeInTheDocument()
      fireEvent.click(screen.getAllByRole('button', { name: 'Zurücksetzen' })[0])
      expect(onReset).toHaveBeenCalled()
    })

    it('shows no reset link while the custom filter is inactive', () => {
      renderPage({ customFilters: custom(false) })
      expect(screen.queryByRole('button', { name: /zurücksetzen/i })).not.toBeInTheDocument()
    })
  })
})
