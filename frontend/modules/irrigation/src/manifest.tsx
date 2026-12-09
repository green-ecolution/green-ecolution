import { lazy } from 'react'
import { Droplets, FolderClosed, PieChart, Route, TreeDeciduous, Trees } from 'lucide-react'
import { WateringStatus } from '@green-ecolution/backend-client'
import type { ModuleManifest } from '@green-ecolution/module-kit/modules/types'
import { irrigationSettingsSection } from './components/settings/settingsSection'
import { IRRIGATION, TREE_KIND, TREES_MODULE } from './lib/targets'
import { treeWateringContribution } from './contribution'
import { irrigationMap } from './map'
import { irrigationPlanning } from './planning'
import { waterCapacity } from './capacity'
import { irrigationAbilities } from './abilities'
import { EVALUATION_READ, irrigationResources } from './resources'

export const irrigationManifest: ModuleManifest = {
  key: IRRIGATION,
  kind: { type: 'task', buildsOn: TREES_MODULE },
  order: 10,
  labelKey: 'irrigation:label',
  icon: Droplets,
  descriptionKey: 'irrigation:description',
  i18n: {
    namespaces: ['treecluster', 'evaluation', 'irrigation'],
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
        to: '/irrigation/clusters',
        labelKey: 'irrigation:nav.clusters',
        icon: FolderClosed,
        section: 'greenspaces',
      },
      {
        key: 'nav-more-evaluation',
        to: '/irrigation/evaluation',
        labelKey: 'irrigation:nav.evaluations',
        icon: PieChart,
        section: 'analysis',
      },
    ],
  },
  routePermissions: {
    '/irrigation/clusters': ['tree_cluster:read'],
    '/irrigation/evaluation': EVALUATION_READ,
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
        link: {
          to: '/irrigation/clusters',
          search: { page: 1, wateringStatuses: [WateringStatus.Bad] },
        },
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
          to: '/irrigation/clusters/$clusterId',
          params: { clusterId },
        }),
      },
    },
  },
  statistics: {
    cluster: {
      icon: Trees,
      labelKey: 'irrigation:statistics.cluster.label',
      chartLabelKey: 'irrigation:statistics.cluster.chartLabel',
      subtitleKey: 'irrigation:statistics.cluster.subtitle',
      to: '/irrigation/clusters',
      companionOf: {
        module: TREES_MODULE,
        kind: TREE_KIND,
        companionKey: 'irrigation:statistics.hero.managedInGroups',
        linkLabelKey: 'irrigation:statistics.hero.viewAllGroupsLink',
      },
    },
  },
  objectContributions: [treeWateringContribution],
  map: irrigationMap,
  planning: irrigationPlanning,
  capacities: [waterCapacity],
  abilities: irrigationAbilities,
  settingsSection: irrigationSettingsSection,
  // Lazy like the other slots; the series exists for any soil-moisture sensor,
  // the tree only adds thresholds and watering events.
  sensorInsights: lazy(() => import('./components/sensor/SensorSoilMoistureChart')),
}

export default irrigationManifest
