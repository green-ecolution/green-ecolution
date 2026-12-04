import { queryOptions } from '@tanstack/react-query'
import type { ModuleSettingField } from '@green-ecolution/backend-client'
import { numberSetting, type NumberSetting } from '@green-ecolution/module-kit/modules/settings'

// The manifest loads this eagerly, so the API client is imported on demand:
// importing the registry must not pin it before a test mocks it.

const MODULE_KEY = 'irrigation'

export interface IrrigationSettings {
  /** liters per tree */
  waterDemand: NumberSetting
  justWateredTtlSecs: NumberSetting
}

export interface IrrigationSettingsUpdate {
  waterDemand?: number
  justWateredTtlSecs?: number
}

const irrigationSettingsOf = (fields: Record<string, ModuleSettingField>): IrrigationSettings => ({
  waterDemand: numberSetting(fields, 'water_demand'),
  justWateredTtlSecs: numberSetting(fields, 'just_watered_ttl_secs'),
})

// Below the core settings key, so invalidating those reaches this one too.
export const irrigationSettingsQueries = {
  byOrganization: (orgId: string) =>
    queryOptions<IrrigationSettings>({
      queryKey: ['organizations', orgId, 'settings', MODULE_KEY],
      queryFn: () =>
        import('@green-ecolution/module-kit/api/backendApi')
          .then(({ settingsApi }) =>
            settingsApi.getModuleSettings({ orgId, moduleKey: MODULE_KEY }),
          )
          .then(irrigationSettingsOf),
    }),
}

export const saveIrrigationSettings = async (
  orgId: string,
  update: IrrigationSettingsUpdate,
): Promise<IrrigationSettings> => {
  const { settingsApi } = await import('@green-ecolution/module-kit/api/backendApi')
  const requestBody: Record<string, number> = {}
  if (update.waterDemand !== undefined) requestBody.water_demand = update.waterDemand
  if (update.justWateredTtlSecs !== undefined) {
    requestBody.just_watered_ttl_secs = update.justWateredTtlSecs
  }
  const fields = await settingsApi.updateModuleSettings({
    orgId,
    moduleKey: MODULE_KEY,
    requestBody,
  })
  return irrigationSettingsOf(fields)
}
