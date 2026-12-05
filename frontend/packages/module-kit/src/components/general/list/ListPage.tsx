import { Fragment, type ReactNode } from 'react'
import { Button, Loading } from '@green-ecolution/ui'
import type { Pagination as PaginationObject } from '../../../api/backendApi'
import EntityList from '../EntityList'
import ListPageHeader from '../ListPageHeader'
import Pagination from '../Pagination'
import ActiveFilterChips, { type FilterChipDescriptor } from './ActiveFilterChips'
import ListFilterDropdown from './ListFilterDropdown'
import ListSearchInput from './ListSearchInput'
import ListToolbar from './ListToolbar'
import { filterChips, type ListFilterSpec } from './listFilters'

export interface Page<T> {
  data: T[]
  pagination: PaginationObject
}

interface ListPageProps<T> {
  title: string
  description: string
  action?: ReactNode
  /** Short figures under the title. */
  meta?: string
  beforeToolbar?: ReactNode
  search: { value: string; onChange: (q: string) => void; label: string; placeholder: string }
  filters?: ListFilterSpec[]
  extraChips?: FilterChipDescriptor[]
  /** Filters a module renders itself: control in the toolbar, chips in the active-filter row. */
  customFilters?: { id: string; control: ReactNode; chips: ReactNode; active: boolean }[]
  sort?: ReactNode
  layout?: 'list' | 'grid'
  /** Shown directly above the items, not while loading or when a filter matched nothing. */
  listHeader?: ReactNode
  /** When false, the result label stays empty while nothing is filtered. */
  unfilteredResultLabel?: boolean
  onReset: () => void
  page: Page<T> | undefined
  /** Overrides the total the API reports, for a view that counts differently. */
  totalUnfiltered?: number
  isPlaceholderData: boolean
  getKey: (item: T) => string
  renderItem: (item: T) => ReactNode
  texts: {
    loading: string
    empty: string
    emptyFiltered: string
    emptyFilteredAction: string
    filterNoOptions: string
    resultCount: (count: number) => string
    resultCountFiltered: (filtered: number, total: number) => string
  }
}

const ListPage = <T,>({
  title,
  description,
  action,
  meta,
  beforeToolbar,
  search,
  filters = [],
  extraChips = [],
  customFilters = [],
  sort = null,
  layout,
  listHeader,
  unfilteredResultLabel = true,
  onReset,
  page,
  totalUnfiltered,
  isPlaceholderData,
  getKey,
  renderItem,
  texts,
}: ListPageProps<T>) => {
  const chips = [...filterChips(filters), ...extraChips]
  const customActive = customFilters.some((filter) => filter.active)
  const isFiltered = search.value.length > 0 || chips.length > 0 || customActive
  const filtered = page?.pagination.totalRecords ?? 0
  const total = totalUnfiltered ?? page?.pagination.totalUnfiltered ?? undefined
  const resultLabel =
    !isFiltered && !unfilteredResultLabel
      ? ''
      : total !== undefined && (isFiltered || (!isPlaceholderData && total !== filtered))
        ? texts.resultCountFiltered(filtered, total)
        : texts.resultCount(total ?? filtered)

  return (
    <div className="container mt-6">
      <ListPageHeader title={title} description={description} action={action} meta={meta} />
      {beforeToolbar}

      <section className={beforeToolbar ? 'mt-6' : undefined}>
        <ListToolbar
          search={
            <ListSearchInput
              value={search.value}
              onChange={search.onChange}
              label={search.label}
              placeholder={search.placeholder}
            />
          }
          filters={
            <>
              {filters.map((filter) => (
                <ListFilterDropdown
                  key={filter.id}
                  label={filter.label}
                  mode={filter.mode}
                  icon={filter.icon}
                  options={filter.options}
                  value={filter.value}
                  onChange={filter.onChange}
                  emptyText={texts.filterNoOptions}
                />
              ))}
              {customFilters.map((filter) => (
                <Fragment key={filter.id}>{filter.control}</Fragment>
              ))}
            </>
          }
          sort={sort}
        />
        <ActiveFilterChips
          chips={chips}
          active={customActive}
          onReset={onReset}
          resultLabel={resultLabel}
        >
          {customFilters.map((filter) => (
            <Fragment key={filter.id}>{filter.chips}</Fragment>
          ))}
        </ActiveFilterChips>

        {!page ? (
          <Loading className="mt-10 justify-center" label={texts.loading} />
        ) : (
          <div
            className="mt-6 transition-opacity duration-200"
            style={{ opacity: isPlaceholderData ? 0.6 : 1 }}
            aria-busy={isPlaceholderData}
          >
            {page.data.length === 0 && isFiltered ? (
              <div className="mt-10 text-center">
                <p className="text-dark-600">{texts.emptyFiltered}</p>
                <Button variant="outline" className="mt-4" onClick={onReset}>
                  {texts.emptyFilteredAction}
                </Button>
              </div>
            ) : (
              <>
                {listHeader}
                <EntityList
                  layout={layout}
                  items={page.data}
                  getKey={getKey}
                  emptyMessage={texts.empty}
                  renderItem={renderItem}
                />
              </>
            )}
            {page.pagination.totalPages > 1 && <Pagination pagination={page.pagination} />}
          </div>
        )}
      </section>
    </div>
  )
}

export default ListPage
