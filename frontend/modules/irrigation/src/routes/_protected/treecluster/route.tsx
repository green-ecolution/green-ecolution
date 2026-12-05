import { createFileRoute } from '@tanstack/react-router'
import { clusterRoutes } from '../../../lib/routes'

export const Route = createFileRoute('/_protected/treecluster')(clusterRoutes.root())
