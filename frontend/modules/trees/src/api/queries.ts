import { infiniteQueryOptions, keepPreviousData, queryOptions } from '@tanstack/react-query'
import type {
  ListResponseTreeResponse,
  ListTreesRequest,
  NearestTreeListResponse,
  TreeMarkerListResponse,
  TreeResponse,
} from '@green-ecolution/backend-client'
import { detailQuery, listQuery } from '@green-ecolution/module-kit/api/entityQueries'
import type { BoundingBox } from '@green-ecolution/module-kit/api/queries'
import { treeApi, type ContributedListFilters } from './client'

export { treesRoots } from './roots'

export const formatBBox = (b: BoundingBox): string =>
  `${b.swLat.toFixed(5)},${b.swLng.toFixed(5)},${b.neLat.toFixed(5)},${b.neLng.toFixed(5)}`

const SEARCH_PER_PAGE = 20

export interface TreeListParams extends ListTreesRequest {
  filters?: ContributedListFilters
}

export interface TreeMarkersParams {
  bbox: BoundingBox
  plantingYears?: number[]
  organizationId?: string
  filters?: ContributedListFilters
}

export const treeQueries = {
  list: listQuery<TreeListParams, ListResponseTreeResponse>(
    ['trees', 'list'],
    ({ filters, ...params } = {}) => treeApi.listTreesFiltered(params, filters),
  ),

  detail: detailQuery<TreeResponse>(['tree'], (id) => treeApi.getTree({ treeId: id })),

  markers: ({ bbox, plantingYears, organizationId, filters = {} }: TreeMarkersParams) =>
    queryOptions<TreeMarkerListResponse>({
      queryKey: ['trees', 'markers', formatBBox(bbox), { plantingYears, organizationId, filters }],
      queryFn: () =>
        treeApi.listTreeMarkersFiltered(
          { bbox: formatBBox(bbox), plantingYear: plantingYears, organizationId },
          filters,
        ),
      placeholderData: keepPreviousData,
      staleTime: 30_000,
    }),

  plantingYears: () =>
    queryOptions<number[]>({
      queryKey: ['planting-years'],
      queryFn: () => treeApi.listPlantingYears(),
    }),

  nearest: (params: { lat: number; lng: number; limit?: number }) =>
    queryOptions<NearestTreeListResponse>({
      queryKey: ['trees', 'nearest', params.lat, params.lng, params.limit],
      queryFn: () =>
        treeApi.getNearestTrees({ lat: params.lat, lng: params.lng, limit: params.limit }),
    }),

  /** Pages through the trees matching `q` (number or species), for pickers. */
  search: (q: string) =>
    infiniteQueryOptions({
      queryKey: ['trees', 'search', q],
      queryFn: ({ pageParam }) =>
        treeApi.listTrees({ page: pageParam, perPage: SEARCH_PER_PAGE, q: q || undefined }),
      initialPageParam: 1,
      getNextPageParam: (lastPage: ListResponseTreeResponse, allPages) => {
        const total = lastPage.pagination?.totalRecords ?? 0
        const loaded = allPages.reduce((sum, page) => sum + (page.data?.length ?? 0), 0)
        return loaded < total ? allPages.length + 1 : undefined
      },
    }),
}
