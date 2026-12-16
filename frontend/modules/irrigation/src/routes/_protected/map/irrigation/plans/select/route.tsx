import { createFileRoute } from '@tanstack/react-router'
import { guardedRoute, qualifiedCrumbRoute } from '@green-ecolution/module-kit/lib/router'

export const Route = createFileRoute('/_protected/map/irrigation/plans/select')(
  guardedRoute(['watering_plan:create'], qualifiedCrumbRoute('irrigation:crumb.routeSelect')),
)
