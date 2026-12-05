import { createFileRoute } from '@tanstack/react-router'
import { sensorRoutes } from '@/lib/routes'

export const Route = createFileRoute('/_protected/sensors/$sensorId')(sensorRoutes.entity())
