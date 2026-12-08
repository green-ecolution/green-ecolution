import { lazy } from 'react'
import type { ModuleTarget } from '@green-ecolution/module-kit/modules/types'
import { treesRoots } from './api/roots'
import { TREE_KIND } from './lib/targets'

// Lazy for the same reason as the map: the manifest sits in the core bundle next to
// the registry, and these components reach back into core modules that import that registry.
export const treeSensorTarget: ModuleTarget = {
  kind: TREE_KIND,
  labelKey: 'trees:sensor.target.tree',
  texts: {
    activateAction: 'trees:sensor.treeTexts.activateAction',
    reassignAction: 'trees:sensor.treeTexts.reassignAction',
    removeLinkAction: 'trees:sensor.treeTexts.removeLinkAction',
    removeConfirmTitle: 'trees:sensor.treeTexts.removeConfirmTitle',
    removeConfirmDescription: 'trees:sensor.treeTexts.removeConfirmDescription',
    activateSuccess: 'trees:sensor.treeTexts.activateSuccess',
    reassignSuccess: 'trees:sensor.treeTexts.reassignSuccess',
    activateConflict: 'trees:sensor.treeTexts.activateConflict',
    reassignNotFound: 'trees:sensor.treeTexts.reassignNotFound',
    reassignConflict: 'trees:sensor.treeTexts.reassignConflict',
    reassignFailed: 'trees:sensor.treeTexts.reassignFailed',
    scanDescription: 'trees:sensor.treeTexts.scanDescription',
    alreadyLinkedDescription: 'trees:sensor.treeTexts.alreadyLinkedDescription',
  },
  invalidate: treesRoots.tree,
  AssignDialog: lazy(() => import('./components/sensor/SensorTreeAssignDialog')),
  WizardStep: lazy(() => import('./components/sensor/wizard/SensorTreeStep')),
  Placement: lazy(() => import('./components/sensor/TreePlacement')),
}
