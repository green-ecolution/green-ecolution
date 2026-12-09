import {
  JSONApiResponse,
  ListResponseTreeResponseFromJSON,
  TreeMarkerListResponseFromJSON,
  TreesApi,
  type ListResponseTreeResponse,
  type ListTreeMarkersRequest,
  type ListTreesRequest,
  type TreeMarkerListResponse,
} from '@green-ecolution/backend-client'
import { configuration } from '@green-ecolution/module-kit/api/backendApi'

/** Filters task modules add to a request, one repeatable `<task>.<name>` parameter each. */
export type ContributedListFilters = Record<string, string[]>

class TreeApi extends TreesApi {
  // The generated requests know no `<task>.<name>` parameters.
  async listTreesFiltered(
    { page, perPage, q, hasSensor, sort, order, plantingYear }: ListTreesRequest,
    filters: ContributedListFilters = {},
  ): Promise<ListResponseTreeResponse> {
    const response = await this.request({
      path: '/v1/trees',
      method: 'GET',
      headers: {},
      query: {
        ...(page != null && { page }),
        ...(perPage != null && { per_page: perPage }),
        ...(q != null && { q }),
        ...(hasSensor != null && { has_sensor: hasSensor }),
        ...(sort != null && { sort }),
        ...(order != null && { order }),
        ...(plantingYear != null && { planting_year: plantingYear }),
        ...filters,
      },
    })
    return new JSONApiResponse(response, ListResponseTreeResponseFromJSON).value()
  }

  async listTreeMarkersFiltered(
    { bbox, plantingYear, organizationId }: ListTreeMarkersRequest,
    filters: ContributedListFilters = {},
  ): Promise<TreeMarkerListResponse> {
    const response = await this.request({
      path: '/v1/trees/markers',
      method: 'GET',
      headers: {},
      query: {
        bbox,
        ...(plantingYear != null && { planting_year: plantingYear }),
        ...(organizationId != null && { organization_id: organizationId }),
        ...filters,
      },
    })
    return new JSONApiResponse(response, TreeMarkerListResponseFromJSON).value()
  }
}

export const treeApi = new TreeApi(configuration)

export type { TreeResponse as Tree } from '@green-ecolution/backend-client'
export type { TreeCreateRequest as TreeCreate } from '@green-ecolution/backend-client'
export type { TreeUpdateRequest as TreeUpdate } from '@green-ecolution/backend-client'
export type { TreeWithDistanceResponse as TreeWithDistance } from '@green-ecolution/backend-client'
