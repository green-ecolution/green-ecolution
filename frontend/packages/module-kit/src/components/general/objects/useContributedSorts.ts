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

const keptSort = (
  entries: ContributionEntry[],
  ownValues: readonly string[],
  raw: string | undefined,
): string | undefined => {
  if (raw === undefined || ownValues.includes(raw)) return raw
  return declaredSorts(entries).some(({ value }) => value === raw) ? raw : undefined
}

/** The `sort` values of the active tasks, for a loader that has no hooks. */
export function contributedSortValues(queryClient: QueryClient, object: ObjectRef): string[] {
  return declaredSorts(cachedObjectContributions(queryClient, object)).map(({ value }) => value)
}

/**
 * The `sort` an inventory list sends, for a loader that has no hooks: one of `ownValues`, or a
 * `<task>.<name>` an active task contributes. A link naming a task sort that is off or unknown
 * gives undefined, so the list sorts by its default instead of the backend answering 400.
 * The component uses `useEffectiveSort`, so loader and component share one query key.
 */
export function effectiveSort(
  queryClient: QueryClient,
  object: ObjectRef,
  ownValues: readonly string[],
  raw: string | undefined,
): string | undefined {
  return keptSort(cachedObjectContributions(queryClient, object), ownValues, raw)
}

export function useEffectiveSort(
  object: ObjectRef,
  ownValues: readonly string[],
  raw: string | undefined,
): string | undefined {
  return keptSort(useObjectContributions(object), ownValues, raw)
}

/** Sort menu entries the active tasks add; the value is sent as `sort=<task>.<name>`. */
export function useContributedSorts(object: ObjectRef): SortOption[] {
  const entries = useObjectContributions(object)
  const { i18n } = useTranslation('common')
  return declaredSorts(entries).map(({ value, sort }) => ({ value, label: i18n.t(sort.labelKey) }))
}
