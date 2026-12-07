import { Radio } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import SettingFields from '@green-ecolution/module-kit/components/settings/organization/SettingFields'
import type { SettingFieldsDraft } from '@green-ecolution/module-kit/modules/settingFields'
import ModuleAreaCard from './ModuleAreaCard'
import { sensorSettingFields } from './useSensorSettingsDraft'

const SensorsCard = ({ draft, locked }: { draft: SettingFieldsDraft; locked: boolean }) => {
  const { t } = useTranslation('settings')

  return (
    <ModuleAreaCard
      icon={Radio}
      title={t('organization.areas.sensors.title')}
      description={t('organization.areas.sensors.description')}
    >
      <SettingFields draft={draft} locked={locked} fields={sensorSettingFields} />
    </ModuleAreaCard>
  )
}

export default SensorsCard
