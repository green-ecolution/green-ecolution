import { entityRoutes } from '@green-ecolution/module-kit/lib/entityRoutes'
import { binQueries } from '../api/queries'
import type { Bin } from '../api/client'
import { BINS } from './targets'

export const binRoutes = entityRoutes<Bin, 'bin'>({
  module: BINS,
  resource: 'waste_bin',
  crumbs: { list: 'bins:crumb.bins', create: 'bins:crumb.new', edit: 'bins:crumb.edit' },
  entity: {
    key: 'bin',
    query: binQueries.detail,
    idParam: 'binId',
    title: (bin) => ({ titleKey: 'bins:detail.title', params: { number: bin.number } }),
    notFound: {
      entityName: { key: 'bins:entity.name' },
      backTo: '/bins',
      backLabel: { key: 'bins:detail.notFoundBackLabel' },
    },
  },
})
