import { lazy } from 'react'
import { defineSettingsSection } from '@green-ecolution/module-kit/modules/settings'
import { useWasteSettingsDraft, type WasteSettingsDraft } from './useWasteSettingsDraft'

export const wasteSettingsSection = defineSettingsSection<WasteSettingsDraft>({
  useDraft: useWasteSettingsDraft,
  Section: lazy(() => import('./WasteSettingsSection')),
})
