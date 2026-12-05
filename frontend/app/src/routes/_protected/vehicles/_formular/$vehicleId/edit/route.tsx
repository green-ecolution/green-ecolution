import { createFileRoute } from '@tanstack/react-router'
import { vehicleRoutes } from '@/lib/routes'

export const Route = createFileRoute('/_protected/vehicles/_formular/$vehicleId/edit')(
  vehicleRoutes.edit(),
)
