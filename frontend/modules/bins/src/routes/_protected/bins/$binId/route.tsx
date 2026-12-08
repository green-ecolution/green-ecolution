import { createFileRoute } from '@tanstack/react-router'
import { binRoutes } from '../../../../lib/routes'

export const Route = createFileRoute('/_protected/bins/$binId')(binRoutes.entity())
