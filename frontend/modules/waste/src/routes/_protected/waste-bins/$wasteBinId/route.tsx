import { createFileRoute } from '@tanstack/react-router'
import { wasteBinRoutes } from '../../../../lib/routes'

export const Route = createFileRoute('/_protected/waste-bins/$wasteBinId')(wasteBinRoutes.entity())
