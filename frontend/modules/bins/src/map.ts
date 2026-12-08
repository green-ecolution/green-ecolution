import { lazy } from 'react'
import type { ModuleMap } from '@green-ecolution/module-kit/modules/types'
import { INTERACTIVE_LAYERS } from './lib/mapStyle'
import { binsMapSearchSchema } from './lib/mapSearch'

// Heavier code loads on demand: the manifest sits in the core bundle next to the registry.
const loadOverview = () => import('./components/map/BinsMapOverview')
const loadOverlay = () => import('./components/map/BinsMapOverlay')

const prefetch: NonNullable<ModuleMap['prefetch']> = (queryClient) => {
  Promise.all([
    import('./api/queries').then(({ binQueries }) =>
      queryClient.prefetchQuery(binQueries.markers()),
    ),
    loadOverview(),
    loadOverlay(),
  ]).catch(() => undefined)
}

export const binsMap: ModuleMap = {
  permissions: ['waste_bin:read'],
  searchSchema: binsMapSearchSchema,
  interactiveLayerIds: INTERACTIVE_LAYERS,
  // The core lists the legend of the coloring a task contributes; bins color neutral.
  legend: undefined,
  prefetch,
  Overview: lazy(loadOverview),
  Toolbar: lazy(() => import('./components/map/BinsMapToolbar')),
  Overlay: lazy(loadOverlay),
  PreviewLayer: lazy(() => import('./components/map/BinsPreviewLayer')),
}
