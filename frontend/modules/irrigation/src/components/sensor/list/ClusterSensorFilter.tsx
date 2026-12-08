import { FolderClosed } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { FilterChip } from '@green-ecolution/ui'
import ListFilterDropdown from '@green-ecolution/module-kit/components/general/list/ListFilterDropdown'
import type { SensorListFilterProps } from '@green-ecolution/module-kit/modules/types'
import { useClusterOptions } from '../../../hooks/useClusterOptions'

export const ClusterSensorFilterControl = ({ value, onChange }: SensorListFilterProps) => {
  const { t } = useTranslation(['irrigation', 'sensor'])
  const { options } = useClusterOptions(value)
  // No 'any' / 'none' options: whether a sensor is linked at all is what the
  // core's link filter next to it already answers.
  return (
    <ListFilterDropdown
      label={t('sensor.list.filterCluster')}
      icon={FolderClosed}
      options={options}
      value={value}
      onChange={onChange}
      emptyText={t('sensor:list.filterNoOptions')}
    />
  )
}

export const ClusterSensorFilterChips = ({ value, onChange }: SensorListFilterProps) => {
  const { t } = useTranslation('irrigation')
  const { labelOf } = useClusterOptions(value)
  return value.map((id) => (
    <FilterChip
      key={id}
      label={labelOf(id) ?? t('sensor.list.clusterUnknown')}
      onRemove={() => onChange(value.filter((other) => other !== id))}
    />
  ))
}
