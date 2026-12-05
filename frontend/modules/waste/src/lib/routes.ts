import { entityRoutes } from '@green-ecolution/module-kit/lib/entityRoutes'
import { wasteBinQueries } from '../api/queries'
import type { WasteBin } from '../api/client'

export const wasteBinRoutes = entityRoutes<WasteBin, 'wasteBin'>({
  module: 'waste',
  resource: 'waste_bin',
  crumbs: { list: 'waste:crumb.bins', create: 'waste:crumb.new', edit: 'waste:crumb.edit' },
  entity: {
    key: 'wasteBin',
    query: wasteBinQueries.detail,
    idParam: 'wasteBinId',
    title: (bin) => ({ titleKey: 'waste:detail.title', params: { number: bin.number } }),
    notFound: {
      entityName: { key: 'waste:entity.name' },
      backTo: '/waste-bins',
      backLabel: { key: 'waste:detail.notFoundBackLabel' },
    },
  },
})
