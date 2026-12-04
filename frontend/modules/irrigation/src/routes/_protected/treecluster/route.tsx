import { createFileRoute } from '@tanstack/react-router'
import { guardedRoute, qualifiedCrumbRoute } from '@green-ecolution/module-kit/lib/router'
import { moduleRoute } from '@green-ecolution/module-kit/modules/moduleRoute'

export const Route = createFileRoute('/_protected/treecluster')(
  moduleRoute(
    'irrigation',
    guardedRoute(['tree_cluster:read'], qualifiedCrumbRoute('irrigation:crumb.clusters')),
  ),
)
