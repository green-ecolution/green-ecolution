import { entityRoutes } from '@green-ecolution/module-kit/lib/entityRoutes'
import { clusterQueries } from '../api/queries'

export const clusterRoutes = entityRoutes({
  module: 'irrigation',
  resource: 'tree_cluster',
  crumbs: { list: 'irrigation:crumb.clusters' },
  entity: {
    key: 'treecluster',
    query: clusterQueries.detail,
    idParam: 'treeclusterId',
    title: (treecluster) => treecluster.name,
    notFound: {
      entityName: { key: 'treecluster:entity.name' },
      backTo: '/treecluster',
      backLabel: { key: 'treecluster:detail.notFoundBackLabel' },
    },
  },
})
