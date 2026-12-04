import { createFileRoute } from '@tanstack/react-router'
import { pluginQuery } from '@green-ecolution/module-kit/api/queries'
import { entityRoute } from '@green-ecolution/module-kit/lib/router'

export const Route = createFileRoute('/_protected/settings/organization/$orgId/plugins/$slug')(
  entityRoute({
    key: 'plugin',
    query: pluginQuery,
    idParam: 'slug',
    title: (plugin) => plugin.name,
    notFound: {
      entityName: { key: 'settings:plugin.entityName' },
      backTo: '/settings/organization',
      backLabel: { key: 'settings:plugin.notFoundBackLabel' },
    },
  }),
)
