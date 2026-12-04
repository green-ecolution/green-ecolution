import { createFileRoute } from '@tanstack/react-router'
import { planPermissionsFor } from '@green-ecolution/module-kit/lib/auth/routePermissions'
import { crumbRoute, guardedRoute } from '@green-ecolution/module-kit/lib/router'
import { moduleManifests } from '@green-ecolution/module-kit/modules/registry'

export const Route = createFileRoute('/_protected/plans/_formular/$planId/status/edit')(
  guardedRoute(planPermissionsFor(moduleManifests, 'update'), crumbRoute('planStatusEdit')),
)
