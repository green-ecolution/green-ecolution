import { FolderClosed } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { FilterChip } from '@green-ecolution/ui'
import ListFilterDropdown from '@green-ecolution/module-kit/components/general/list/ListFilterDropdown'
import type {
  ContributedFilterControlProps,
  FilterControlProps,
} from '@green-ecolution/module-kit/modules/types'
import { useClusterOptions } from '../../hooks/useClusterOptions'

// The backend reads `any` and `none` as "in some group" and "in no group".
const ANY = 'any'
const NONE = 'none'

const useChoiceLabels = () => {
  const { t } = useTranslation('irrigation', { keyPrefix: 'tree.list' })
  return { [ANY]: t('clusterOptionAny'), [NONE]: t('clusterOptionNone') } as Record<string, string>
}

export const ClusterFilterControl = ({ label, value, onChange }: ContributedFilterControlProps) => {
  const { t } = useTranslation('irrigation', { keyPrefix: 'tree.list' })
  const { options } = useClusterOptions(value.filter((id) => id !== ANY && id !== NONE))
  const choiceLabels = useChoiceLabels()
  // `any` and `none` ask whether a tree is in a group at all, so they exclude each other and the groups.
  const handleChange = (values: string[]) => {
    const last = values[values.length - 1]
    if (last === ANY || last === NONE) onChange([last])
    else onChange(values.filter((id) => id !== ANY && id !== NONE))
  }

  return (
    <ListFilterDropdown
      label={label}
      icon={FolderClosed}
      options={[
        { value: ANY, label: choiceLabels[ANY] },
        { value: NONE, label: choiceLabels[NONE] },
        ...options,
      ]}
      value={value}
      onChange={handleChange}
      emptyText={t('filterNoOptions')}
    />
  )
}

export const ClusterFilterChips = ({ value, onChange }: FilterControlProps) => {
  const { t } = useTranslation('irrigation', { keyPrefix: 'tree.list' })
  const { labelOf } = useClusterOptions(value.filter((id) => id !== ANY && id !== NONE))
  const choiceLabels = useChoiceLabels()
  return value.map((id) => (
    <FilterChip
      key={id}
      label={choiceLabels[id] ?? labelOf(id) ?? t('clusterUnknown')}
      onRemove={() => onChange(value.filter((other) => other !== id))}
    />
  ))
}
