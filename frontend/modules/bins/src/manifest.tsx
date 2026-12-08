import { Trash2 } from 'lucide-react'
import type { ModuleManifest } from '@green-ecolution/module-kit/modules/types'
import { binsMap } from './map'
import { BIN_KIND, BINS } from './lib/targets'
import { binsResources } from './resources'
import { binSensorTarget } from './sensorTargets'

export const binsManifest: ModuleManifest = {
  key: BINS,
  kind: { type: 'inventory' },
  order: 15,
  labelKey: 'bins:label',
  icon: Trash2,
  descriptionKey: 'bins:description',
  i18n: {
    namespaces: ['bins'],
    // One `import()` per language literal, so each language gets its own chunk.
    load: async (lng) =>
      lng === 'en'
        ? (await import('./locales/en')).default
        : (await import('./locales/de')).default,
  },
  objects: [{ kind: BIN_KIND, labelKey: 'bins:entity.bin', icon: Trash2 }],
  nav: {
    links: [
      {
        key: 'nav-assets-bins',
        to: '/bins',
        labelKey: 'bins:nav.bins',
        icon: Trash2,
        section: 'assets',
      },
    ],
  },
  routePermissions: {
    '/bins': ['waste_bin:read'],
  },
  resources: binsResources,
  dashboard: {
    setupStep: {
      titleKey: 'bins:dashboard.setup.title',
      textKey: 'bins:dashboard.setup.text',
      actionKey: 'bins:dashboard.setup.action',
      link: { to: '/bins/new' },
      totalKind: BIN_KIND,
      permission: 'waste_bin:create',
      town: {
        placeKey: 'bins:dashboard.setup.town.place',
        placeTextKey: 'bins:dashboard.setup.town.placeText',
        announceKey: 'bins:dashboard.setup.town.announce',
        doneKey: 'bins:dashboard.setup.town.done',
        load: () => import('./town').then((m) => m.default),
      },
    },
  },
  map: binsMap,
  targets: [binSensorTarget],
  statistics: {
    bin: {
      icon: Trash2,
      labelKey: 'bins:statistics.bin.label',
      to: '/bins',
    },
  },
}

export default binsManifest
