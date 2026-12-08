import { http, HttpResponse } from 'msw'
import {
  probeItemContribution,
  probeModule,
  probeKey,
} from '@green-ecolution/module-kit/testing/probeManifest'
import { API_BASE } from '@green-ecolution/module-kit/testing/api'
import { server } from '@green-ecolution/module-kit/testing/mocks/server'
import type { ModuleManifest } from '@green-ecolution/module-kit/modules/types'

/** The kit's probe task `chore`, building on the bins instead of the probe inventory. */
export const probeBinTask = (): ModuleManifest =>
  probeModule('chore', {
    kind: { type: 'task', buildsOn: 'bins' },
    labelKey: probeKey('chore.label'),
    descriptionKey: probeKey('chore.description'),
    objectContributions: [{ ...probeItemContribution, kind: 'bin' }],
  })

/** Which modules the tenant has switched on; `bins` always. */
export const activateModules = (...tasks: string[]) =>
  server.use(
    http.get(`${API_BASE}/v1/modules`, () =>
      HttpResponse.json({
        modules: [
          { key: 'bins', kind: 'inventory' },
          ...tasks.map((key) => ({ key, kind: 'task' })),
        ],
        organizations: [{ organizationId: 'org-1', active: ['bins', ...tasks] }],
      }),
    ),
  )

/** The ids of every states request the probe task received, one array per request. */
export const answerChoreStates = (
  states: (ids: string[]) => Record<string, { status: string }>,
) => {
  const requests: string[][] = []
  server.use(
    http.post(`${API_BASE}/v1/chore/items/states`, async ({ request }) => {
      const { ids } = (await request.json()) as { ids: string[] }
      requests.push(ids)
      return HttpResponse.json(states(ids))
    }),
  )
  return requests
}
