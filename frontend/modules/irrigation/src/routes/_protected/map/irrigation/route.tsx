import { createFileRoute } from '@tanstack/react-router'
import { moduleRoute } from '@green-ecolution/module-kit/modules/moduleRoute'

export const Route = createFileRoute('/_protected/map/irrigation')(moduleRoute('irrigation', {}))
