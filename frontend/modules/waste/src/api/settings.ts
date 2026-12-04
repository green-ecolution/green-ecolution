import { queryOptions } from '@tanstack/react-query'
import type { ModuleSettingField } from '@green-ecolution/backend-client'
import { numberSetting, type NumberSetting } from '@green-ecolution/module-kit/modules/settings'

// The manifest loads this eagerly, so the API client is imported on demand:
// importing the registry must not pin it before a test mocks it.

const MODULE_KEY = 'waste'

export interface WasteSettings {
  /** percent */
  fullThreshold: NumberSetting
}

export interface WasteSettingsUpdate {
  fullThreshold?: number
}

const wasteSettingsOf = (fields: Record<string, ModuleSettingField>): WasteSettings => ({
  fullThreshold: numberSetting(fields, 'full_threshold'),
})

// Below the core settings key, so invalidating those reaches this one too.
export const wasteSettingsQueries = {
  byOrganization: (orgId: string) =>
    queryOptions<WasteSettings>({
      queryKey: ['organizations', orgId, 'settings', MODULE_KEY],
      queryFn: () =>
        import('@green-ecolution/module-kit/api/backendApi')
          .then(({ settingsApi }) =>
            settingsApi.getModuleSettings({ orgId, moduleKey: MODULE_KEY }),
          )
          .then(wasteSettingsOf),
    }),
}

export const saveWasteSettings = async (
  orgId: string,
  update: WasteSettingsUpdate,
): Promise<WasteSettings> => {
  const { settingsApi } = await import('@green-ecolution/module-kit/api/backendApi')
  const requestBody: Record<string, number> = {}
  if (update.fullThreshold !== undefined) requestBody.full_threshold = update.fullThreshold
  const fields = await settingsApi.updateModuleSettings({
    orgId,
    moduleKey: MODULE_KEY,
    requestBody,
  })
  return wasteSettingsOf(fields)
}
