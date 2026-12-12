import { createFileRoute } from '@tanstack/react-router'
import { guardedRoute, qualifiedCrumbRoute } from '@green-ecolution/module-kit/lib/router'

export const Route = createFileRoute('/_protected/map/trees/new')(
  guardedRoute(['tree:create'], qualifiedCrumbRoute('trees:crumb.new')),
)
