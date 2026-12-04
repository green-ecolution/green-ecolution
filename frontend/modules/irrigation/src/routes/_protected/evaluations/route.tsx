import { createFileRoute } from '@tanstack/react-router'
import { guardedRoute, qualifiedCrumbRoute } from '@green-ecolution/module-kit/lib/router'
import { moduleRoute } from '@green-ecolution/module-kit/modules/moduleRoute'
import { EVALUATION_READ } from '../../../resources'

export const Route = createFileRoute('/_protected/evaluations')(
  moduleRoute(
    'irrigation',
    guardedRoute(EVALUATION_READ, qualifiedCrumbRoute('irrigation:crumb.evaluations')),
  ),
)
