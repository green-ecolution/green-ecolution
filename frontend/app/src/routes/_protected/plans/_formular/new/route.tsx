import { createFileRoute } from '@tanstack/react-router'
import { planPermissionsFor } from '@green-ecolution/module-kit/lib/auth/routePermissions'
import { crumbRoute, guardedRoute } from '@green-ecolution/module-kit/lib/router'
import { moduleManifests } from '@green-ecolution/module-kit/modules/registry'

export const Route = createFileRoute('/_protected/plans/_formular/new')(
  guardedRoute(planPermissionsFor(moduleManifests, 'create'), crumbRoute('planNew')),
)
