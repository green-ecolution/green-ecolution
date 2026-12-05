import { createFileRoute } from '@tanstack/react-router'
import { wasteBinRoutes } from '../../../../../lib/routes'

export const Route = createFileRoute('/_protected/waste-bins/_formular/new')(
  wasteBinRoutes.create(),
)
