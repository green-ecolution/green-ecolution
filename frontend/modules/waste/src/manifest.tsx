import { Trash2 } from 'lucide-react'
import { FillStateDto } from '@green-ecolution/backend-client'
import type { ModuleManifest } from '@green-ecolution/module-kit/modules/types'
import { wasteMap } from './map'
import { wastePlanning } from './planning'
import { cargoVolumeCapacity } from './capacity'
import { wasteAbilities } from './abilities'
import { WASTE } from './lib/targets'
import { wasteResources } from './resources'
import { binSensorTarget } from './sensorTargets'
import { wasteSettingsSection } from './components/settings/settingsSection'

export const wasteManifest: ModuleManifest = {
  key: WASTE,
  kind: { type: 'task' },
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
  nav: {
    links: [
      {
        key: 'nav-assets-waste-bins',
        to: '/waste-bins',
        labelKey: 'waste:nav.bins',
        icon: Trash2,
        section: 'assets',
      },
    ],
  },
  routePermissions: {
    '/waste-bins': ['waste_bin:read'],
  },
  resources: wasteResources,
  roleTemplates: [
    { key: 'waste_collection', nameKey: 'waste:roles.waste_collection', icon: Trash2 },
  ],
  dashboard: {
    figures: {
      bin_full: {
        labelKey: 'waste:dashboard.figures.binFull',
        link: { to: '/waste-bins', search: { page: 1, fillState: FillStateDto.Full } },
      },
    },
    attention: {
      bin_full: {
        icon: Trash2,
        titleKey: 'waste:dashboard.attention.title',
        kindLabelKey: 'waste:dashboard.attention.kind',
        reasonKey: 'waste:dashboard.attention.binFull',
        stateKey: 'waste:dashboard.attention.state',
        link: (binId) => ({ to: '/waste-bins/$wasteBinId', params: { wasteBinId: binId } }),
      },
    },
    setupStep: {
      titleKey: 'waste:dashboard.setup.title',
      textKey: 'waste:dashboard.setup.text',
      actionKey: 'waste:dashboard.setup.action',
      link: { to: '/waste-bins/new' },
      totalKind: 'bin',
      permission: 'waste_bin:create',
      town: {
        placeKey: 'waste:dashboard.setup.town.place',
        placeTextKey: 'waste:dashboard.setup.town.placeText',
        announceKey: 'waste:dashboard.setup.town.announce',
        doneKey: 'waste:dashboard.setup.town.done',
        load: () => import('./town').then((m) => m.default),
      },
    },
  },
  map: wasteMap,
  planning: wastePlanning,
  capacities: [cargoVolumeCapacity],
  abilities: wasteAbilities,
  targets: [binSensorTarget],
  settingsSection: wasteSettingsSection,
  statistics: {
    bin: {
      icon: Trash2,
      labelKey: 'waste:statistics.bin.label',
      to: '/waste-bins',
    },
  },
}

export default wasteManifest
