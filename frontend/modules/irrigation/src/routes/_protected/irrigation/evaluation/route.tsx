import { createFileRoute } from '@tanstack/react-router'
import { guardedRoute, qualifiedCrumbRoute } from '@green-ecolution/module-kit/lib/router'
import { EVALUATION_READ } from '../../../../resources'

export const Route = createFileRoute('/_protected/irrigation/evaluation')(
  guardedRoute(EVALUATION_READ, qualifiedCrumbRoute('irrigation:crumb.evaluations')),
)
