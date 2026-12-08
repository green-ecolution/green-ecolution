import { createFileRoute } from '@tanstack/react-router'
import { binRoutes } from '../../../../../../lib/routes'

export const Route = createFileRoute('/_protected/bins/_formular/$binId/edit')(binRoutes.edit())
