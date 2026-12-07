import {
  wasteFullThresholdMax,
  wasteFullThresholdMin,
  wasteValidateFullThreshold,
  type ValidationIssue,
} from '@green-ecolution/domain-wasm'
import {
  defineModuleSettings,
  type SettingFieldSpec,
} from '@green-ecolution/module-kit/modules/settingFields'
import { WASTE } from '../../lib/targets'

// wasm-bindgen emits `(input: number) => any`; tighten the return type at the boundary.
const thresholdValidator = wasteValidateFullThreshold as (percent: number) => ValidationIssue | null

export const wasteSettingFields: readonly SettingFieldSpec[] = [
  {
    name: 'fullThreshold',
    wireKey: 'full_threshold',
    label: 'waste:settings.fullThresholdLabel',
    description: 'waste:settings.fullThresholdHint',
    unit: 'waste:settings.fullThresholdUnit',
    usual: 'waste:settings.percent',
    validate: thresholdValidator,
    min: wasteFullThresholdMin,
    max: wasteFullThresholdMax,
  },
]

export const wasteSettingsSection = defineModuleSettings({
  moduleKey: WASTE,
  fields: wasteSettingFields,
})
