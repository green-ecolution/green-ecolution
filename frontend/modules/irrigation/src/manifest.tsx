import { lazy } from 'react'
import { Droplets, FolderClosed, PieChart, Route, TreeDeciduous, Trees } from 'lucide-react'
import { WateringStatus } from '@green-ecolution/backend-client'
import Tree from '@green-ecolution/module-kit/components/icons/Tree'
import type { ModuleManifest } from '@green-ecolution/module-kit/modules/types'
import { irrigationSettingsSection } from './components/settings/settingsSection'
import { IRRIGATION } from './lib/targets'
import { irrigationMap } from './map'
import { irrigationPlanning } from './planning'
import { waterCapacity } from './capacity'
import { irrigationAbilities } from './abilities'
import { EVALUATION_READ, irrigationResources } from './resources'
import { treeSensorTarget } from './sensorTargets'

export const irrigationManifest: ModuleManifest = {
  key: IRRIGATION,
  kind: { type: 'task' },
  order: 10,
  labelKey: 'irrigation:label',
  icon: Droplets,
  descriptionKey: 'irrigation:description',
  i18n: {
    namespaces: ['tree', 'treecluster', 'evaluation', 'irrigation'],
    // One `import()` per language literal, so each language gets its own chunk.
    load: async (lng) =>
      lng === 'en'
        ? (await import('./locales/en')).default
        : (await import('./locales/de')).default,
  },
  nav: {
    links: [
      {
        key: 'nav-green-spaces-clusters',
        to: '/treecluster',
        labelKey: 'irrigation:nav.clusters',
        icon: FolderClosed,
        section: 'greenspaces',
      },
      {
        key: 'nav-green-spaces-trees',
        to: '/trees',
        labelKey: 'irrigation:nav.trees',
        icon: Tree,
        section: 'greenspaces',
      },
      {
        key: 'nav-more-evaluation',
        to: '/evaluations',
        labelKey: 'irrigation:nav.evaluations',
        icon: PieChart,
        section: 'analysis',
      },
    ],
  },
  routePermissions: {
    '/trees': ['tree:read'],
    '/treecluster': ['tree_cluster:read'],
    '/evaluations': EVALUATION_READ,
  },
  resources: irrigationResources,
  roleTemplates: [
    { key: 'tree_care', nameKey: 'irrigation:roles.tree_care', icon: TreeDeciduous },
    { key: 'route_planning', nameKey: 'irrigation:roles.route_planning', icon: Route },
  ],
  dashboard: {
    figures: {
      cluster_bad: {
        labelKey: 'irrigation:dashboard.figures.clusterBad',
        link: { to: '/treecluster', search: { page: 1, wateringStatuses: [WateringStatus.Bad] } },
      },
    },
    attention: {
      cluster_dry: {
        icon: FolderClosed,
        kindLabelKey: 'irrigation:dashboard.attention.kind',
        reasonKey: 'irrigation:dashboard.attention.clusterDry',
        stateKey: {
          critical: 'irrigation:dashboard.attention.stateCritical',
          warning: 'irrigation:dashboard.attention.stateWarning',
        },
        link: (clusterId) => ({
          to: '/treecluster/$treeclusterId',
          params: { treeclusterId: clusterId },
        }),
      },
    },
    setupStep: {
      titleKey: 'irrigation:dashboard.setup.title',
      textKey: 'irrigation:dashboard.setup.text',
      actionKey: 'irrigation:dashboard.setup.action',
      link: { to: '/map/tree/new' },
      totalKind: 'tree',
      permission: 'tree:create',
      town: {
        placeKey: 'irrigation:dashboard.setup.town.place',
        placeTextKey: 'irrigation:dashboard.setup.town.placeText',
        announceKey: 'irrigation:dashboard.setup.town.announce',
        doneKey: 'irrigation:dashboard.setup.town.done',
        load: () => import('./town').then((m) => m.default),
      },
    },
  },
  statistics: {
    tree: {
      icon: TreeDeciduous,
      labelKey: 'irrigation:statistics.tree.label',
      chartLabelKey: 'irrigation:statistics.tree.chartLabel',
      to: '/treecluster',
      hero: {
        companionKind: 'cluster',
        companionKey: 'irrigation:statistics.hero.managedInGroups',
        linkLabelKey: 'irrigation:statistics.hero.viewAllGroupsLink',
      },
    },
    cluster: {
      icon: Trees,
      labelKey: 'irrigation:statistics.cluster.label',
      chartLabelKey: 'irrigation:statistics.cluster.chartLabel',
      subtitleKey: 'irrigation:statistics.cluster.subtitle',
      to: '/treecluster',
    },
  },
  map: irrigationMap,
  planning: irrigationPlanning,
  capacities: [waterCapacity],
  abilities: irrigationAbilities,
  targets: [treeSensorTarget],
  settingsSection: irrigationSettingsSection,
  // Lazy like the other slots; the series exists for any soil-moisture sensor,
  // the tree only adds thresholds and watering events.
  sensorInsights: lazy(() => import('./components/sensor/SensorSoilMoistureChart')),
}

export default irrigationManifest
