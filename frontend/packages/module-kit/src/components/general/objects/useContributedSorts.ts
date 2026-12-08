import { useTranslation } from 'react-i18next'
import type { QueryClient } from '@tanstack/react-query'
import {
  cachedObjectContributions,
  useObjectContributions,
  type ContributionEntry,
  type ObjectRef,
} from '../../../modules/objectContributions'
import type { SortOption } from '../list/ListSortMenu'

const declaredSorts = (entries: ContributionEntry[]) =>
  entries.flatMap(({ manifest, contribution }) =>
    (contribution.sorts ?? []).map((sort) => ({ value: `${manifest.key}.${sort.name}`, sort })),
  )

/**
 * The `sort` values of the active tasks, for a loader that has no hooks. A link may still name
 * the sort of a task that is off; the backend refuses it, so the list falls back to its own.
 */
export function contributedSortValues(queryClient: QueryClient, object: ObjectRef): string[] {
  return declaredSorts(cachedObjectContributions(queryClient, object)).map(({ value }) => value)
}

/** Sort menu entries the active tasks add; the value is sent as `sort=<task>.<name>`. */
export function useContributedSorts(object: ObjectRef): SortOption[] {
  const entries = useObjectContributions(object)
  const { i18n } = useTranslation('common')
  return declaredSorts(entries).map(({ value, sort }) => ({ value, label: i18n.t(sort.labelKey) }))
}
