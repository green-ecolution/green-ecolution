import { createFileRoute } from '@tanstack/react-router'
import { moduleRoute } from '@green-ecolution/module-kit/modules/moduleRoute'
import { binRoutes } from '../../../lib/routes'

export const Route = createFileRoute('/_protected/bins')(moduleRoute('bins', binRoutes.root()))
