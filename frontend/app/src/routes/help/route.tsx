import { createFileRoute } from '@tanstack/react-router'
import { crumbRoute } from '@green-ecolution/module-kit/lib/router'

export const Route = createFileRoute('/help')(crumbRoute('handbook'))
