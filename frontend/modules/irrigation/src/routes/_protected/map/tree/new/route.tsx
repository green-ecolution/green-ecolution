import { createFileRoute } from '@tanstack/react-router'
import { guardedRoute, qualifiedCrumbRoute } from '@green-ecolution/module-kit/lib/router'
import { moduleRoute } from '@green-ecolution/module-kit/modules/moduleRoute'

export const Route = createFileRoute('/_protected/map/tree/new')(
  moduleRoute(
    'irrigation',
    guardedRoute(['tree:create'], qualifiedCrumbRoute('irrigation:crumb.treeLocationNew')),
  ),
)
