import type { QueryKey } from '@tanstack/react-query'
import { http, HttpResponse } from 'msw'
import type { BinResponse, BinStateResponse } from '@green-ecolution/backend-client'
import { API_BASE } from '@green-ecolution/module-kit/testing/api'
import { server } from '@green-ecolution/module-kit/testing/mocks/server'

export const bin = (id: string, number: string, volumeLiters = 1100): BinResponse =>
  ({ id, number, volumeLiters, latitude: 54.78, longitude: 9.43 }) as BinResponse

export const fillState = (
  state: BinStateResponse['fillState'],
  fillPercent?: number,
): BinStateResponse => ({ fillState: state, fillPercent })

/** Stands in for `@green-ecolution/module-bins/public`: the bins come from `listBins`, however a test arranges them. */
export async function binsPublicMock(listBins: () => Promise<BinResponse[]>) {
  const { queryOptions } = await import('@tanstack/react-query')
  const { inIdOrder } = await import('@green-ecolution/module-kit/api/entityQueries')
  const queryKey: QueryKey = ['bins', 'markers']
  const markers = () => queryOptions({ queryKey, queryFn: listBins })
  return {
    BINS: 'bins',
    BIN_KIND: 'bin',
    binQueries: {
      markers,
      byIds: (ids: string[]) =>
        queryOptions({
          queryKey,
          queryFn: listBins,
          select: (bins) => inIdOrder(bins, ids, ({ id }) => id),
        }),
    },
  }
}

/** Answers the waste states endpoint; returns the ids of every request it received. */
export const answerFillStates = (
  states: (ids: string[]) => Record<string, BinStateResponse> | Response,
) => {
  const requests: string[][] = []
  server.use(
    http.post(`${API_BASE}/v1/waste/bins/states`, async ({ request }) => {
      const { ids } = (await request.json()) as { ids: string[] }
      requests.push(ids)
      const answer = states(ids)
      if (answer instanceof Response) return answer
      return HttpResponse.json(
        Object.fromEntries(
          Object.entries(answer).map(([id, { fillState, fillPercent, ...rest }]) => [
            id,
            {
              fill_state: fillState,
              fill_percent: fillPercent ?? null,
              fill_measured_at: rest.fillMeasuredAt ?? null,
              last_emptied_at: rest.lastEmptiedAt ?? null,
            },
          ]),
        ),
      )
    }),
  )
  return requests
}
