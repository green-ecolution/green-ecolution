import { useTranslation } from 'react-i18next'
import { useObjectContributions, type ObjectRef } from '../../../modules/objectContributions'
import type { I18nKey } from '../../../modules/types'
import { listFilterValue } from '../../../lib/targets'
import type { ListFilterSpec } from '../list/listFilters'

export type ContributedFilterSearch = Record<string, unknown>

export function useContributedFilters(
  object: ObjectRef,
  search: ContributedFilterSearch,
  onChange: (param: string, values: string[]) => void,
): { specs: ListFilterSpec[]; params: Record<string, string[]> } {
  const entries = useObjectContributions(object)
  const { i18n } = useTranslation('common')
  const translate = (key: I18nKey) => i18n.t(key)

  const declared = entries.flatMap(({ manifest, contribution }) =>
    (contribution.filters ?? []).map((filter) => ({
      param: `${manifest.key}.${filter.name}`,
      filter,
    })),
  )

  const specs = declared.map(({ param, filter }): ListFilterSpec => ({
    id: param,
    label: translate(filter.labelKey),
    mode: filter.mode,
    options: filter.options.map(({ value, labelKey }) => ({ value, label: translate(labelKey) })),
    value: listFilterValue(search, param),
    onChange: (values) => onChange(param, values),
  }))

  const params = Object.fromEntries(
    declared.flatMap(({ param }) => {
      const values = listFilterValue(search, param)
      return values.length > 0 ? [[param, values]] : []
    }),
  )

  return { specs, params }
}
