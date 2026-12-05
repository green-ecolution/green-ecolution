import { createFileRoute } from '@tanstack/react-router'
import { treeRoutes } from '../../../../lib/routes'

export const Route = createFileRoute('/_protected/trees/$treeId')(treeRoutes.entity())
