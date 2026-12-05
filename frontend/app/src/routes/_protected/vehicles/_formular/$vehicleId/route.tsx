import { createFileRoute } from '@tanstack/react-router'
import { vehicleFormRoutes } from '@/lib/routes'

export const Route = createFileRoute('/_protected/vehicles/_formular/$vehicleId')(
  vehicleFormRoutes.entity(),
)
