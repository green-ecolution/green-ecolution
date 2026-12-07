import { http, HttpResponse } from 'msw'
import { API_BASE } from '../api'

const baseUrl = API_BASE

export const handlers = [
  http.get(`${baseUrl}/v1/modules`, () =>
    HttpResponse.json({
      modules: ['alpha'],
      organizations: [{ organizationId: 'org-1', active: ['alpha'] }],
    }),
  ),

  http.get(`${baseUrl}/v1/plugins/views`, () => HttpResponse.json([])),

  // Sensor API handlers
  http.get(`${baseUrl}/v1/sensor`, () => {
    return HttpResponse.json({
      data: [
        { id: 'sensor-1', status: 'online' },
        { id: 'sensor-2', status: 'offline' },
      ],
      pagination: { page: 1, limit: 10, total: 2 },
    })
  }),
]
