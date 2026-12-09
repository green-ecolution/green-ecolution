import { entityRoutes } from '@green-ecolution/module-kit/lib/entityRoutes'
import { treeQueries } from '../api/queries'
import type { Tree } from '../api/client'
import { TREES } from './targets'

export const treeRoutes = entityRoutes<Tree, 'tree'>({
  module: TREES,
  resource: 'tree',
  crumbs: { list: 'trees:crumb.trees', create: 'trees:crumb.new' },
  entity: {
    key: 'tree',
    query: treeQueries.detail,
    idParam: 'treeId',
    title: (tree) => ({ titleKey: 'trees:detail.title', params: { number: tree.number } }),
    notFound: {
      entityName: { key: 'trees:entity.name' },
      backTo: '/trees',
      backLabel: { key: 'trees:detail.notFoundBackLabel' },
    },
  },
})
