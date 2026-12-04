import type { ModuleSettingField } from '@green-ecolution/backend-client'
import type { ModuleSettingsDraft, ModuleSettingsSection } from './types'

export const defineSettingsSection = <D extends ModuleSettingsDraft>(
  section: ModuleSettingsSection<D>,
): ModuleSettingsSection =>
  // The page hands a section only the draft its own `useDraft` returned.
  section as unknown as ModuleSettingsSection

export interface NumberSetting {
  value: number
  inheritedValue: number
}

/** One numeric field of `GET /organizations/{id}/settings/{module}`, by its key. */
export const numberSetting = (
  fields: Record<string, ModuleSettingField>,
  key: string,
): NumberSetting => {
  const field = fields[key]
  if (typeof field?.value !== 'number' || typeof field.inheritedValue !== 'number') {
    throw new Error(`module setting "${key}" is missing or not a number`)
  }
  return { value: field.value, inheritedValue: field.inheritedValue }
}
