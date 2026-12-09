import { createFileRoute } from '@tanstack/react-router'
import { moduleRoute } from '@green-ecolution/module-kit/modules/moduleRoute'
import { treeRoutes } from '../../../lib/routes'

export const Route = createFileRoute('/_protected/trees')(moduleRoute('trees', treeRoutes.root()))
