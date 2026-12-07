import {
  irrigationJustWateredTtlMaxHours,
  irrigationJustWateredTtlMinHours,
  irrigationValidateJustWateredTtlHours,
  irrigationValidateWaterDemand,
  irrigationWaterDemandMax,
  irrigationWaterDemandMin,
  type ValidationIssue,
} from '@green-ecolution/domain-wasm'
import {
  defineModuleSettings,
  type SettingFieldSpec,
} from '@green-ecolution/module-kit/modules/settingFields'
import { IRRIGATION } from '../../lib/targets'

// wasm-bindgen emits `(input: number) => any`; tighten the return type at the boundary.
const waterDemandValidator = irrigationValidateWaterDemand as (
  liters: number,
) => ValidationIssue | null
const justWateredTtlValidator = irrigationValidateJustWateredTtlHours as (
  hours: number,
) => ValidationIssue | null

export const irrigationSettingFields: readonly SettingFieldSpec[] = [
  {
    name: 'waterDemand',
    wireKey: 'water_demand',
    label: 'irrigation:settings.waterDemandLabel',
    description: 'irrigation:settings.waterDemandHint',
    unit: 'irrigation:settings.waterDemandUnit',
    usual: 'irrigation:settings.liters',
    validate: waterDemandValidator,
    min: irrigationWaterDemandMin,
    max: irrigationWaterDemandMax,
  },
  {
    name: 'justWateredTtlHours',
    wireKey: 'just_watered_ttl_secs',
    label: 'irrigation:settings.justWateredTtlLabel',
    description: 'irrigation:settings.justWateredTtlHint',
    unit: 'irrigation:settings.justWateredTtlUnit',
    usual: 'irrigation:settings.hours',
    validate: justWateredTtlValidator,
    min: irrigationJustWateredTtlMinHours,
    max: irrigationJustWateredTtlMaxHours,
    scale: 3600,
  },
]

export const irrigationSettingsSection = defineModuleSettings({
  moduleKey: IRRIGATION,
  fields: irrigationSettingFields,
})
