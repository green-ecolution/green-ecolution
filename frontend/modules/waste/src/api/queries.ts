import { queryOptions } from '@tanstack/react-query'
import { fetchAllPages, inIdOrder } from '@green-ecolution/module-kit/api/entityQueries'
import { wasteBinApi, type WasteBin } from './client'

export { wasteRoots } from './roots'

const fetchAllBins = () =>
  fetchAllPages((page, perPage) => wasteBinApi.listWasteBins({ page, perPage }))

const MARKERS_KEY = ['waste-bins', 'markers'] as const
const MARKERS_STALE_TIME = 5 * 60_000

export const wasteBinQueries = {
  markers: () =>
    queryOptions<WasteBin[]>({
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
    queryOptions<WasteBin[], Error, WasteBin[]>({
      queryKey: MARKERS_KEY,
      queryFn: fetchAllBins,
      staleTime: MARKERS_STALE_TIME,
      select: (bins) => inIdOrder(bins, ids, (bin) => bin.id),
    }),
}
