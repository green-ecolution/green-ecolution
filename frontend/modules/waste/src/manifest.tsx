import { Trash2 } from 'lucide-react'
import type { ModuleManifest } from '@green-ecolution/module-kit/modules/types'
import { wastePlanning } from './planning'
import { cargoVolumeCapacity } from './capacity'
import { wasteAbilities } from './abilities'
import { BINS_MODULE, WASTE } from './lib/targets'
import { binFillContribution } from './contribution'
import { wasteResources } from './resources'
import { wasteSettingsSection } from './components/settings/settingsSection'

export const wasteManifest: ModuleManifest = {
  key: WASTE,
  kind: { type: 'task', buildsOn: BINS_MODULE },
  order: 20,
  labelKey: 'waste:label',
  icon: Trash2,
  descriptionKey: 'waste:description',
  i18n: {
    namespaces: ['waste'],
    // One `import()` per language literal, so each language gets its own chunk.
    load: async (lng) =>
      lng === 'en'
        ? (await import('./locales/en')).default
        : (await import('./locales/de')).default,
  },
  resources: wasteResources,
  roleTemplates: [
    { key: 'waste_collection', nameKey: 'waste:roles.waste_collection', icon: Trash2 },
  ],
  dashboard: {
    figures: {
      bin_full: {
        labelKey: 'waste:dashboard.figures.binFull',
        link: { to: '/bins', search: { page: 1, 'waste.fill_state': ['full'] } },
      },
    },
    attention: {
      bin_full: {
        icon: Trash2,
        titleKey: 'waste:dashboard.attention.title',
        kindLabelKey: 'waste:dashboard.attention.kind',
        reasonKey: 'waste:dashboard.attention.binFull',
        stateKey: 'waste:dashboard.attention.state',
        link: (binId) => ({ to: '/bins/$binId', params: { binId } }),
      },
    },
  },
  objectContributions: [binFillContribution],
  planning: wastePlanning,
  capacities: [cargoVolumeCapacity],
  abilities: wasteAbilities,
  settingsSection: wasteSettingsSection,
}

export default wasteManifest
