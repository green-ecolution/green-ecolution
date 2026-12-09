import { createFileRoute } from '@tanstack/react-router'
import { guardedRoute, qualifiedCrumbRoute } from '@green-ecolution/module-kit/lib/router'
import { moduleRoute } from '@green-ecolution/module-kit/modules/moduleRoute'
import { TREES } from '../../../../../lib/targets'

export const Route = createFileRoute('/_protected/map/trees/new')(
  moduleRoute(TREES, guardedRoute(['tree:create'], qualifiedCrumbRoute('trees:crumb.new'))),
)
