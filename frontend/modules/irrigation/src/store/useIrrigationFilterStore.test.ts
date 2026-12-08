import { describe, it, expect, beforeEach } from 'vitest'
import useStore, { emptyFilters } from './useIrrigationFilterStore'

describe('useIrrigationFilterStore', () => {
  beforeEach(() => {
    useStore.setState({ filterDraft: emptyFilters() })
  })

  it('replaces the status tags', () => {
    useStore.getState().setFilterStatusTags(['good'])
    expect(useStore.getState().filterDraft.statusTags).toEqual(['good'])
  })

  it('resets the draft to the empty state', () => {
    useStore.getState().setFilterStatusTags(['good'])

    useStore.getState().resetFilterDraft()

    expect(useStore.getState().filterDraft).toEqual(emptyFilters())
  })

  it('replaces the draft with the applied filters', () => {
    useStore.getState().seedFilterDraft({ statusTags: ['bad'] })

    expect(useStore.getState().filterDraft).toEqual({ statusTags: ['bad'] })
  })
})
