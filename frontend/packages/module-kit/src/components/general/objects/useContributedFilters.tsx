import { Suspense } from 'react'
import { useTranslation } from 'react-i18next'
import type { QueryClient } from '@tanstack/react-query'
import {
  cachedObjectContributions,
  useObjectContributions,
  type ContributionEntry,
  type ObjectRef,
} from '../../../modules/objectContributions'
import type { I18nKey } from '../../../modules/types'
import { listFilterValue } from '../../../lib/targets'
import type { CustomListFilter, ListFilterSpec } from '../list/listFilters'

export type ContributedFilterSearch = Record<string, unknown>

const declaredFilters = (entries: ContributionEntry[]) =>
  entries.flatMap(({ manifest, contribution }) =>
    (contribution.filters ?? []).map((filter) => ({
      param: `${manifest.key}.${filter.name}`,
      filter,
    })),
  )

const activeParams = (
  declared: ReturnType<typeof declaredFilters>,
  search: ContributedFilterSearch,
): Record<string, string[]> =>
  Object.fromEntries(
    declared.flatMap(({ param }) => {
      const values = listFilterValue(search, param)
      return values.length > 0 ? [[param, values]] : []
    }),
  )

/**
 * The filter parameters a list component sends, for a loader that has no hooks: only filters
 * the active tasks declare, so the prefetch and the component share one query key.
 */
export function contributedFilterParams(
  queryClient: QueryClient,
  object: ObjectRef,
  search: ContributedFilterSearch,
): Record<string, string[]> {
  return activeParams(declaredFilters(cachedObjectContributions(queryClient, object)), search)
}

/** `customFilters` are the filters that bring their own control; their `id` is the search param. */
export function useContributedFilters(
  object: ObjectRef,
  search: ContributedFilterSearch,
  onChange: (param: string, values: string[]) => void,
): {
  specs: ListFilterSpec[]
  customFilters: CustomListFilter[]
  params: Record<string, string[]>
} {
  const entries = useObjectContributions(object)
  const { i18n } = useTranslation('common')
  const translate = (key: I18nKey) => i18n.t(key)

  const declared = declaredFilters(entries)

  const specs = declared.flatMap(({ param, filter }): ListFilterSpec[] =>
    filter.Control
      ? []
      : [
          {
            id: param,
            label: translate(filter.labelKey),
            mode: filter.mode,
            options: filter.options.map(({ value, labelKey }) => ({
              value,
              label: translate(labelKey),
            })),
            value: listFilterValue(search, param),
            onChange: (values) => onChange(param, values),
          },
        ],
  )

  const customFilters = declared.flatMap(({ param, filter }): CustomListFilter[] => {
    if (!filter.Control) return []
    const { Control, Chips } = filter
    const value = listFilterValue(search, param)
    const change = (values: string[]) => onChange(param, values)
    return [
      {
        id: param,
        control: (
          <Suspense fallback={null}>
            <Control value={value} onChange={change} label={translate(filter.labelKey)} />
          </Suspense>
        ),
        chips: (
          <Suspense fallback={null}>
            <Chips value={value} onChange={change} />
          </Suspense>
        ),
        active: value.length > 0,
      },
    ]
  })

  const params = activeParams(declared, search)

  return { specs, customFilters, params }
}
