import { lazy } from 'react'
import type { ModuleMap } from '@green-ecolution/module-kit/modules/types'
import { INTERACTIVE_LAYERS } from './lib/mapStyle'
import { treesMapSearchSchema } from './lib/mapSearch'

// Heavier code loads on demand: the manifest sits in the core bundle next to the registry.
const loadOverview = () => import('./components/map/TreesMapOverview')

// The trees load per viewport once the map is close enough, so only the code is worth fetching early.
const prefetch: NonNullable<ModuleMap['prefetch']> = () => {
  loadOverview().catch(() => undefined)
}

// No preview layer: the start page's preview never zooms in far enough to show single trees.
export const treesMap: ModuleMap = {
  permissions: ['tree:read'],
  navSection: 'greenspaces',
  searchSchema: treesMapSearchSchema,
  interactiveLayerIds: INTERACTIVE_LAYERS,
  // The core lists the legend of the coloring a task contributes; trees color neutral.
  legend: undefined,
  prefetch,
  Overview: lazy(loadOverview),
  Toolbar: lazy(() => import('./components/map/TreesMapToolbar')),
}
