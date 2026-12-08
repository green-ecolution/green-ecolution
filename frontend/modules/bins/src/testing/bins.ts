import { http, HttpResponse } from 'msw'
import type { BinResponse } from '@green-ecolution/backend-client'
import { API_BASE, wirePage } from '@green-ecolution/module-kit/testing/api'

const baseUrl = `${API_BASE}/v1`

export const BIN_FIRST_ID = '0190a8e9-7c4f-7000-8000-00000000b001'
export const BIN_SECOND_ID = '0190a8e9-7c4f-7000-8000-00000000b002'

// Wire format: the generated client maps these snake_case keys to camelCase.
const wireBin = (bin: BinResponse) => ({
  id: bin.id,
  number: bin.number,
  latitude: bin.latitude,
  longitude: bin.longitude,
  volume_liters: bin.volumeLiters,
  depth_cm: bin.depthCm,
  organization_id: bin.organizationId,
  provider: bin.provider ?? null,
  sensor_id: bin.sensorId ?? null,
  created_at: bin.createdAt,
  updated_at: bin.updatedAt,
})

export const binFixtures: BinResponse[] = [
  {
    id: BIN_FIRST_ID,
    number: 'B-0042',
    latitude: 54.7836,
    longitude: 9.4321,
    volumeLiters: 1100,
    depthCm: 120,
    organizationId: 'org-1',
    sensorId: 'eui-a84041000181c2f1',
    createdAt: '2026-10-01T00:00:00Z',
    updatedAt: '2026-10-27T08:30:00Z',
  },
  {
    id: BIN_SECOND_ID,
    number: 'B-0043',
    latitude: 54.7801,
    longitude: 9.4402,
    volumeLiters: 240,
    depthCm: 90,
    organizationId: 'org-1',
    sensorId: null,
    createdAt: '2026-10-02T00:00:00Z',
    updatedAt: '2026-10-27T07:00:00Z',
  },
]

const page = (bins: BinResponse[]) =>
  wirePage(bins.map(wireBin), { totalUnfiltered: binFixtures.length })

/** The `<task>.<name>` parameters of the last list request, for tests of contributed filters. */
export const listRequests: URLSearchParams[] = []

export const binHandlers = [
  http.get(`${baseUrl}/bins`, ({ request }) => {
    const url = new URL(request.url)
    listRequests.push(url.searchParams)
    const number = url.searchParams.get('number')?.toLowerCase()
    const bins = binFixtures.filter((bin) => !number || bin.number.toLowerCase().includes(number))
    return HttpResponse.json(page(bins))
  }),

  http.get(`${baseUrl}/bins/:id`, ({ params }) => {
    const bin = binFixtures.find((candidate) => candidate.id === params.id)
    return bin
      ? HttpResponse.json(wireBin(bin))
      : HttpResponse.json({ error: 'not found' }, { status: 404 })
  }),

  http.post(`${baseUrl}/bins`, async ({ request }) => {
    const body = (await request.json()) as Record<string, unknown>
    return HttpResponse.json(
      { ...wireBin(binFixtures[1]), ...body, id: '0190a8e9-7c4f-7000-8000-00000000b0ff' },
      { status: 201 },
    )
  }),

  http.put(`${baseUrl}/bins/:id`, async ({ params, request }) => {
    const body = (await request.json()) as Record<string, unknown>
    const bin = binFixtures.find((candidate) => candidate.id === params.id)
    return bin
      ? HttpResponse.json({ ...wireBin(bin), ...body })
      : HttpResponse.json({ error: 'not found' }, { status: 404 })
  }),

  http.delete(`${baseUrl}/bins/:id`, () => new HttpResponse(null, { status: 204 })),
]
