import {
  BinsApi,
  WasteBinStatesApi,
  type BinResponse,
  type BinStateResponse,
} from '@green-ecolution/backend-client'
import { configuration } from '@green-ecolution/module-kit/api/backendApi'

/** A bin with its fill state, as the collection planning reads it until it contributes to bins. */
export type WasteBin = BinResponse & BinStateResponse

const binsApi = new BinsApi(configuration)
const statesApi = new WasteBinStatesApi(configuration)

export const wasteBinApi = {
  async listWasteBins(params: { page: number; perPage: number }) {
    const { data, pagination } = await binsApi.listBins(params)
    const states = await statesApi.binStatesByIds({
      objectIdsBody: { ids: data.map(({ id }) => id) },
    })
    return {
      data: data.map((bin): WasteBin => ({
        ...bin,
        ...((states[bin.id] as BinStateResponse | undefined) ?? { fillState: 'unknown' }),
      })),
      pagination,
    }
  },
}
