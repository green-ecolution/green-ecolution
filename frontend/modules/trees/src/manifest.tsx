import { TreeDeciduous } from 'lucide-react'
import Tree from '@green-ecolution/module-kit/components/icons/Tree'
import type { ModuleManifest } from '@green-ecolution/module-kit/modules/types'
import { treesMap } from './map'
import { TREE_KIND, TREES } from './lib/targets'
import { treesResources } from './resources'
import { treeSensorTarget } from './sensorTargets'

export const treesManifest: ModuleManifest = {
  key: TREES,
  kind: { type: 'inventory' },
  order: 5,
  labelKey: 'trees:label',
  icon: Tree,
  descriptionKey: 'trees:description',
  i18n: {
    namespaces: ['trees'],
    // One `import()` per language literal, so each language gets its own chunk.
    load: async (lng) =>
      lng === 'en'
        ? (await import('./locales/en')).default
        : (await import('./locales/de')).default,
  },
  objects: [{ kind: TREE_KIND, labelKey: 'trees:entity.tree', icon: Tree }],
  nav: {
    links: [
      {
        key: 'nav-green-spaces-trees',
        to: '/trees',
        labelKey: 'trees:nav.trees',
        icon: Tree,
        section: 'greenspaces',
      },
    ],
  },
  routePermissions: {
    '/trees': ['tree:read'],
  },
  resources: treesResources,
  dashboard: {
    setupStep: {
      titleKey: 'trees:dashboard.setup.title',
      textKey: 'trees:dashboard.setup.text',
      actionKey: 'trees:dashboard.setup.action',
      link: { to: '/map/trees/new' },
      totalKind: TREE_KIND,
      permission: 'tree:create',
      town: {
        placeKey: 'trees:dashboard.setup.town.place',
        placeTextKey: 'trees:dashboard.setup.town.placeText',
        announceKey: 'trees:dashboard.setup.town.announce',
        doneKey: 'trees:dashboard.setup.town.done',
        load: () => import('./town').then((m) => m.default),
      },
    },
  },
  map: treesMap,
  targets: [treeSensorTarget],
  statistics: {
    tree: {
      icon: TreeDeciduous,
      labelKey: 'trees:statistics.tree.label',
      chartLabelKey: 'trees:statistics.tree.chartLabel',
      to: '/trees',
      hero: {},
    },
  },
}

export default treesManifest
