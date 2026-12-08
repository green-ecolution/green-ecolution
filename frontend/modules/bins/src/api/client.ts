import {
  BinsApi,
  JSONApiResponse,
  ListResponseBinResponseFromJSON,
  type ListBinsRequest,
  type ListResponseBinResponse,
} from '@green-ecolution/backend-client'
import { configuration } from '@green-ecolution/module-kit/api/backendApi'

/** Filters task modules add to the list, one repeatable `<task>.<name>` parameter each. */
export type ContributedListFilters = Record<string, string[]>

class BinApi extends BinsApi {
  // The generated `listBins` knows no `<task>.<name>` parameters.
  async listBinsFiltered(
    { page, perPage, number, organizationId }: ListBinsRequest,
    filters: ContributedListFilters = {},
  ): Promise<ListResponseBinResponse> {
    const response = await this.request({
      path: '/v1/bins',
      method: 'GET',
      headers: {},
      query: {
        ...(page != null && { page }),
        ...(perPage != null && { per_page: perPage }),
        ...(number != null && { number }),
        ...(organizationId != null && { organization_id: organizationId }),
        ...filters,
      },
    })
    return new JSONApiResponse(response, ListResponseBinResponseFromJSON).value()
  }
}

export const binApi = new BinApi(configuration)

export type { BinResponse as Bin } from '@green-ecolution/backend-client'
export type { BinCreateRequest as BinCreate } from '@green-ecolution/backend-client'
export type { BinUpdateRequest as BinUpdate } from '@green-ecolution/backend-client'
