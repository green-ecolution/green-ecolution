import { http, HttpResponse } from 'msw'
import { API_BASE } from '../api'

export const handlers = [
  http.get(`${API_BASE}/v1/modules`, () =>
    HttpResponse.json({
      modules: [{ key: 'alpha', kind: 'task' }],
      organizations: [{ organizationId: 'org-1', active: ['alpha'] }],
    }),
  ),

  http.post(`${API_BASE}/v1/chore/items/states`, async ({ request }) => {
    const { ids } = (await request.json()) as { ids: string[] }
    return HttpResponse.json(Object.fromEntries(ids.map((id) => [id, { status: 'ok' }])))
  }),

  http.get(`${API_BASE}/v1/chore/items/states`, ({ request }) => {
    const bbox = new URL(request.url).searchParams.get('bbox')
    return HttpResponse.json(bbox ? { 'item-1': { status: 'late' } } : {})
  }),

  http.get(`${API_BASE}/v1/plugins/views`, () => HttpResponse.json([])),

  // Sensor API handlers
  http.get(`${API_BASE}/v1/sensor`, () => {
    return HttpResponse.json({
      data: [
        { id: 'sensor-1', status: 'online' },
        { id: 'sensor-2', status: 'offline' },
      ],
      pagination: { page: 1, limit: 10, total: 2 },
    })
  }),
]
