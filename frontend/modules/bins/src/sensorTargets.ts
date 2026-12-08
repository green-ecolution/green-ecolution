import { lazy } from 'react'
import type { ModuleTarget } from '@green-ecolution/module-kit/modules/types'
import { binRoots } from './api/roots'
import { BIN_KIND } from './lib/targets'

// Lazy for the same reason as the map: the manifest sits in the core bundle next to
// the registry, and these components reach back into core modules that import that registry.
export const binSensorTarget: ModuleTarget = {
  kind: BIN_KIND,
  labelKey: 'bins:sensor.target.bin',
  texts: {
    activateAction: 'bins:sensor.binTexts.activateAction',
    reassignAction: 'bins:sensor.binTexts.reassignAction',
    removeLinkAction: 'bins:sensor.binTexts.removeLinkAction',
    removeConfirmTitle: 'bins:sensor.binTexts.removeConfirmTitle',
    removeConfirmDescription: 'bins:sensor.binTexts.removeConfirmDescription',
    activateSuccess: 'bins:sensor.binTexts.activateSuccess',
    reassignSuccess: 'bins:sensor.binTexts.reassignSuccess',
    activateConflict: 'bins:sensor.binTexts.activateConflict',
    reassignNotFound: 'bins:sensor.binTexts.reassignNotFound',
    reassignConflict: 'bins:sensor.binTexts.reassignConflict',
    reassignFailed: 'bins:sensor.binTexts.reassignFailed',
    scanDescription: 'bins:sensor.binTexts.scanDescription',
    alreadyLinkedDescription: 'bins:sensor.binTexts.alreadyLinkedDescription',
  },
  invalidate: binRoots.bin,
  AssignDialog: lazy(() => import('./components/sensor/SensorBinAssignDialog')),
  WizardStep: lazy(() => import('./components/sensor/wizard/SensorBinStep')),
  Placement: lazy(() => import('./components/sensor/BinPlacement')),
}
