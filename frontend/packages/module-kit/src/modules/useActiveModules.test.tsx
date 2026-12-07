import { describe, expect, it } from 'vitest'
import type { ModuleListResponse } from '@green-ecolution/backend-client'
import { activeManifestsFrom, activeModuleKeys } from './activeModules'
import type { ModuleManifest } from './types'

const manifest = (key: string) => ({ key }) as ModuleManifest

const response: ModuleListResponse = {
  modules: [
    { key: 'alpha', kind: 'task' },
    { key: 'beta', kind: 'task' },
  ],
  organizations: [
    { organizationId: 'a', active: ['alpha'] },
    { organizationId: 'b', active: [] },
  ],
}

describe('activeModuleKeys', () => {
  it('unites the modules active in any reachable organization', () => {
    expect(activeModuleKeys(response)).toEqual(new Set(['alpha']))
  })

  it('is empty when no organization has a module', () => {
    expect(
      activeModuleKeys({ modules: [{ key: 'beta', kind: 'task' }], organizations: [] }),
    ).toEqual(new Set())
  })
})

describe('activeManifestsFrom', () => {
  const manifests = [manifest('alpha'), manifest('beta')]

  it('keeps manifests active in at least one visible organization', () => {
    expect(activeManifestsFrom(manifests, response).map((m) => m.key)).toEqual(['alpha'])
  })

  it('drops manifests of modules the backend does not register', () => {
    const active = activeManifestsFrom(manifests, {
      modules: [{ key: 'alpha', kind: 'task' }],
      organizations: [{ organizationId: 'a', active: ['alpha', 'beta'] }],
    })
    expect(active.map((m) => m.key)).toEqual(['alpha'])
  })
})
