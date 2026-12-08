import type { ComponentType, ReactNode } from 'react'
import type { FilterChipDescriptor } from './ActiveFilterChips'

export interface ListFilterSpec {
  id: string
  label: string
  mode?: 'multi' | 'single'
  icon?: ComponentType<{ className?: string }>
  options: { value: string; label: string }[]
  value: string[]
  onChange: (values: string[]) => void
  chipLabel?: (value: string) => string
}

/** A filter a module renders itself: control in the toolbar, chips in the active-filter row. */
export interface CustomListFilter {
  id: string
  control: ReactNode
  chips: ReactNode
  active: boolean
}

export const filterChips = (filters: ListFilterSpec[]): FilterChipDescriptor[] =>
  filters.flatMap((filter) =>
    filter.value.map((value) => ({
      id: `${filter.id}-${value}`,
      label:
        filter.chipLabel?.(value) ??
        filter.options.find((option) => option.value === value)?.label ??
        value,
      onRemove: () => filter.onChange(filter.value.filter((v) => v !== value)),
    })),
  )
