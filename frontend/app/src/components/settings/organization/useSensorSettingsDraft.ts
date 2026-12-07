import {
  defectStreakMax,
  defectStreakMin,
  sensorOfflineAfterMaxHours,
  sensorOfflineAfterMinHours,
  validateDefectStreak,
  validateSensorOfflineAfterHours,
  type ValidationIssue,
} from '@green-ecolution/domain-wasm'
import { useQuery } from '@tanstack/react-query'
import { settingsQueries } from '@green-ecolution/module-kit/api/queries'
import {
  useSettingFieldsState,
  type SettingFieldSpec,
  type SettingFieldsDraft,
} from '@green-ecolution/module-kit/modules/settingFields'
import { useSettingsMutations } from '@/hooks/useSettingsMutations'

// wasm-bindgen emits `(input: number) => any`; tighten the return type at the boundary.
const offlineAfterValidator = validateSensorOfflineAfterHours as (
  hours: number,
) => ValidationIssue | null
const defectStreakValidator = validateDefectStreak as (count: number) => ValidationIssue | null

export const sensorSettingFields: readonly SettingFieldSpec[] = [
  {
    name: 'offlineAfterHours',
    wireKey: 'sensorOfflineAfterSecs',
    label: 'settings:organization.areas.sensors.offlineAfterLabel',
    description: 'settings:organization.areas.sensors.offlineAfterHint',
    unit: 'settings:organization.areas.sensors.offlineAfterUnit',
    usual: 'settings:organization.areas.sensors.hours',
    validate: offlineAfterValidator,
    min: sensorOfflineAfterMinHours,
    max: sensorOfflineAfterMaxHours,
    scale: 3600,
  },
  {
    name: 'defectStreak',
    wireKey: 'defectStreak',
    label: 'settings:organization.areas.sensors.defectStreakLabel',
    description: 'settings:organization.areas.sensors.defectStreakHint',
    unit: 'settings:organization.areas.sensors.defectStreakUnit',
    usual: 'settings:organization.areas.sensors.readings',
    validate: defectStreakValidator,
    min: defectStreakMin,
    max: defectStreakMax,
  },
]

export const useSensorSettingsDraft = (
  organizationId: string,
  { enabled }: { enabled: boolean },
): SettingFieldsDraft => {
  const { updateSettings } = useSettingsMutations()
  const { data, error } = useQuery({
    ...settingsQueries.byOrganization(organizationId),
    enabled,
    select: ({ sensorOfflineAfterSecs, defectStreak }) => ({
      sensorOfflineAfterSecs,
      defectStreak,
    }),
  })
  return useSettingFieldsState({
    fields: sensorSettingFields,
    organizationId,
    enabled,
    values: data,
    error,
    save: (body) => updateSettings.mutateAsync({ orgId: organizationId, body }),
  })
}
