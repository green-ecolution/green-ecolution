import { entityRoutes } from '@green-ecolution/module-kit/lib/entityRoutes'
import { clusterQueries, treeQueries } from '../api/queries'

export const treeRoutes = entityRoutes({
  module: 'irrigation',
  resource: 'tree',
  crumbs: { list: 'irrigation:crumb.trees' },
  entity: {
    key: 'tree',
    query: treeQueries.detail,
    idParam: 'treeId',
    title: (tree) => ({ titleKey: 'tree:detail.title', params: { number: tree.number } }),
    notFound: {
      entityName: { key: 'tree:entity.name' },
      backTo: '/trees',
      backLabel: { key: 'tree:detail.notFoundBackLabel' },
    },
  },
})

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
