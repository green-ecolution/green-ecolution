import { queryOptions } from '@tanstack/react-query'
import type {
  BinResponse,
  ListBinsRequest,
  ListResponseBinResponse,
} from '@green-ecolution/backend-client'
import {
  detailQuery,
  fetchAllPages,
  inIdOrder,
  listQuery,
} from '@green-ecolution/module-kit/api/entityQueries'
import { binApi, type ContributedListFilters } from './client'

export { binRoots } from './roots'

const fetchAllBins = () =>
  fetchAllPages((page, perPage) => binApi.listBinsFiltered({ page, perPage }))

const MARKERS_KEY = ['bins', 'markers'] as const
const MARKERS_STALE_TIME = 5 * 60_000

export interface BinListParams extends ListBinsRequest {
  filters?: ContributedListFilters
}

const list = listQuery<BinListParams, ListResponseBinResponse>(
  ['bins', 'list'],
  ({ filters, ...params } = {}) => binApi.listBinsFiltered(params, filters),
)

export const binQueries = {
  all: () => ['bins'] as const,

  list,

  markers: () =>
    queryOptions<BinResponse[]>({
      queryKey: MARKERS_KEY,
      queryFn: fetchAllBins,
      staleTime: MARKERS_STALE_TIME,
    }),

  /**
   * The bins behind a plan's stops, in stop order. Reads the visible bins the
   * map already holds; stops the reader may not see, or that were deleted, are
   * missing from the result.
   */
  byIds: (ids: string[]) =>
    queryOptions<BinResponse[], Error, BinResponse[]>({
      queryKey: MARKERS_KEY,
      queryFn: fetchAllBins,
      staleTime: MARKERS_STALE_TIME,
      select: (bins) => inIdOrder(bins, ids, (bin) => bin.id),
    }),

  detail: detailQuery<BinResponse>(['bins'], (id) => binApi.getBin({ binId: id })),
}
