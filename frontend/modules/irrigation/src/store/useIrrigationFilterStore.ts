import { create } from 'zustand'
import { devtools } from 'zustand/middleware'
import { immer } from 'zustand/middleware/immer'

export interface Filters {
  statusTags: string[]
}

export const emptyFilters = (): Filters => ({ statusTags: [] })

// Staging state for the filter dialog: seeded from the URL search params on
// open, written back to the URL on submit. The URL stays the source of truth
// for the applied filters.
export interface FilterDraftSlice {
  filterDraft: Filters
  setFilterStatusTags: (value: string[]) => void
  seedFilterDraft: (filters: Filters) => void
  resetFilterDraft: () => void
}

const useIrrigationFilterStore = create<FilterDraftSlice>()(
  devtools(
    immer((set) => ({
      filterDraft: emptyFilters(),

      setFilterStatusTags: (value) =>
        set((state) => {
          state.filterDraft.statusTags = value
        }),

      seedFilterDraft: (filters) =>
        set((state) => {
          state.filterDraft = filters
        }),

      resetFilterDraft: () =>
        set((state) => {
          state.filterDraft = emptyFilters()
        }),
    })),
    { name: 'irrigation-filter' },
  ),
)

export default useIrrigationFilterStore
