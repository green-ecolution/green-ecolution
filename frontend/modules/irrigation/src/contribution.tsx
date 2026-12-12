import { lazy } from 'react'
import { queryOptions } from '@tanstack/react-query'
import { WateringStatus, type TreeStateResponse } from '@green-ecolution/backend-client'
import { defineObjectContribution } from '@green-ecolution/module-kit/modules/defineObjectContribution'
import { irrigationRoots } from './api/roots'
import { treeStatesByIds, treeStatesInBbox } from './api/states'
import ClusterSensorLine, { ClusterPickerLine } from './components/tree/ClusterSensorLine'
import TreeListLine from './components/tree/TreeListLine'
import TreeWateringSection from './components/tree/TreeWateringSection'
import WateringStatusBadge from './components/tree/WateringStatusBadge'
import { wateringStatusColoring } from './lib/mapStyle'
import { TREE_KIND } from './lib/targets'

// Components that reach the API client load on demand: the manifest sits in the core bundle
// next to the registry, and the client reaches back to it.
const loadClusterFilter = () => import('./components/tree/ClusterFilterControl')
const loadSensorFilter = () => import('./components/sensor/list/ClusterSensorFilter')

/** Sensors of the given clusters; under the core's `['sensors']` key so sensor invalidation reaches it. */
const sensorIdsOfClusters = (clusterIds: string[]) => {
  const sortedIds = clusterIds.slice().sort()
  return queryOptions<string[]>({
    queryKey: ['sensors', 'by-cluster', sortedIds],
    queryFn: () =>
      import('./api/queries').then(({ fetchSensorIdsOfClusters }) =>
        fetchSensorIdsOfClusters(sortedIds),
      ),
  })
}

const wateringStatusOptions = Object.values(WateringStatus).map((value) => ({
  value,
  labelKey: `irrigation:enums.wateringStatus.${value}.label` as const,
}))

export const treeWateringContribution = defineObjectContribution<TreeStateResponse>({
  kind: TREE_KIND,
  statesByIds: treeStatesByIds,
  statesInBbox: treeStatesInBbox,
  Badge: WateringStatusBadge,
  DetailSection: TreeWateringSection,
  PickerLine: ClusterPickerLine,
  ListLine: TreeListLine,
  SensorLine: ClusterSensorLine,
  filters: [
    {
      name: 'watering_status',
      labelKey: 'irrigation:tree.list.filterStatus',
      options: wateringStatusOptions,
    },
    {
      name: 'cluster',
      labelKey: 'irrigation:tree.list.filterCluster',
      Control: lazy(() => loadClusterFilter().then((m) => ({ default: m.ClusterFilterControl }))),
      Chips: lazy(() => loadClusterFilter().then((m) => ({ default: m.ClusterFilterChips }))),
    },
  ],
  sorts: [
    { name: 'watering_status', labelKey: 'irrigation:tree.list.sortStatus' },
    { name: 'last_watered', labelKey: 'irrigation:tree.list.sortLastWatered' },
    { name: 'cluster', labelKey: 'irrigation:tree.list.sortCluster' },
  ],
  mapFilters: ['watering_status'],
  MapLayer: lazy(() => import('./components/map/TreeClusterUnderlay')),
  coloring: {
    labelKey: 'irrigation:map.statusLegend.heading',
    coloring: wateringStatusColoring,
    toValue: (state) => state?.wateringStatus ?? WateringStatus.Unknown,
  },
  // A tree change moves the centroid of its group and can change the group's status.
  invalidates: [...irrigationRoots.cluster, ...irrigationRoots.treeState],
  sensorListFilter: {
    // Shared sensor-list links carry the clusters as `clusterIds`.
    param: 'clusterIds',
    Control: lazy(() =>
      loadSensorFilter().then((m) => ({ default: m.ClusterSensorFilterControl })),
    ),
    Chips: lazy(() => loadSensorFilter().then((m) => ({ default: m.ClusterSensorFilterChips }))),
    sensorIds: sensorIdsOfClusters,
  },
  town: async () => (await import('./town')).default,
})
