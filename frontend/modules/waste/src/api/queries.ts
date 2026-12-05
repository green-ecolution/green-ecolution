import { queryOptions } from '@tanstack/react-query'
import type {
  ListResponseWasteBinResponse,
  ListWasteBinsRequest,
  WasteBinResponse,
} from '@green-ecolution/backend-client'
import {
  detailQuery,
  fetchAllPages,
  inIdOrder,
  listQuery,
} from '@green-ecolution/module-kit/api/entityQueries'
import { wasteBinApi } from './client'

export { wasteRoots } from './roots'

const fetchAllBins = () =>
  fetchAllPages((page, perPage) => wasteBinApi.listWasteBins({ page, perPage }))

const MARKERS_KEY = ['waste-bins', 'markers'] as const
const MARKERS_STALE_TIME = 5 * 60_000

const list = listQuery<ListWasteBinsRequest, ListResponseWasteBinResponse>(
  ['waste-bins', 'list'],
  (params) => wasteBinApi.listWasteBins(params),
)

export const wasteBinQueries = {
  all: () => ['waste-bins'] as const,

  list,

  markers: () =>
    queryOptions<WasteBinResponse[]>({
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
    queryOptions<WasteBinResponse[], Error, WasteBinResponse[]>({
      queryKey: MARKERS_KEY,
      queryFn: fetchAllBins,
      staleTime: MARKERS_STALE_TIME,
      select: (bins) => inIdOrder(bins, ids, (bin) => bin.id),
    }),

  detail: detailQuery<WasteBinResponse>(['waste-bins'], (id) =>
    wasteBinApi.getWasteBin({ wasteBinId: id }),
  ),
}
