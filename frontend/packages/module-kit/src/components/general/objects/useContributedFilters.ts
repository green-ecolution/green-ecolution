import { useTranslation } from 'react-i18next'
import type { QueryClient } from '@tanstack/react-query'
import { modulesQuery } from '../../../api/queries'
import { activeManifestsFrom } from '../../../modules/activeModules'
import {
  contributionsFor,
  useObjectContributions,
  type ContributionEntry,
  type ObjectRef,
} from '../../../modules/objectContributions'
import { moduleManifests } from '../../../modules/registry'
import type { I18nKey } from '../../../modules/types'
import { listFilterValue } from '../../../lib/targets'
import type { ListFilterSpec } from '../list/listFilters'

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
 * the active tasks declare, so the prefetch and the component share one query key. A loader
 * runs after the module guard, which has the modules in the cache.
 */
export function contributedFilterParams(
  queryClient: QueryClient,
  object: ObjectRef,
  search: ContributedFilterSearch,
): Record<string, string[]> {
  const modules = queryClient.getQueryData(modulesQuery().queryKey)
  if (!modules) return {}
  const active = new Set(activeManifestsFrom(moduleManifests, modules).map(({ key }) => key))
  return activeParams(declaredFilters(contributionsFor(moduleManifests, active, object)), search)
}

export function useContributedFilters(
  object: ObjectRef,
  search: ContributedFilterSearch,
  onChange: (param: string, values: string[]) => void,
): { specs: ListFilterSpec[]; params: Record<string, string[]> } {
  const entries = useObjectContributions(object)
  const { i18n } = useTranslation('common')
  const translate = (key: I18nKey) => i18n.t(key)

  const declared = declaredFilters(entries)

  const specs = declared.map(({ param, filter }): ListFilterSpec => ({
    id: param,
    label: translate(filter.labelKey),
    mode: filter.mode,
    options: filter.options.map(({ value, labelKey }) => ({ value, label: translate(labelKey) })),
    value: listFilterValue(search, param),
    onChange: (values) => onChange(param, values),
  }))

  const params = activeParams(declared, search)

  return { specs, params }
}
