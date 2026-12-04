import { describe, it, expect } from 'vitest'
import type { RoleResponse } from '@green-ecolution/backend-client'
import {
  NO_PERMISSIONS,
  UNRESTRICTED,
  permissionsOf,
  satisfies,
  CORE_RESOURCES,
  readPermissionsOf,
  resourcesFor,
} from './permissions'
import { probeResourcesModule } from '../../testing/probeManifest'

const userWithRoles = (...permissionSets: string[][]): RoleResponse[] =>
  permissionSets.map(
    (permissions, index) =>
      ({
        id: `role-${index}`,
        name: `Rolle ${index}`,
        description: '',
        organizationId: null,
        permissions,
        createdAt: '2026-07-27T00:00:00Z',
      }) as unknown as RoleResponse,
  )

describe('permissionsOf', () => {
  it('unions the permissions of all assigned roles', () => {
    const perms = permissionsOf(userWithRoles(['region:read'], ['vehicle:read', 'vehicle:update']))

    expect(perms).not.toBe(UNRESTRICTED)
    expect([...(perms as ReadonlySet<string>)].sort()).toEqual([
      'region:read',
      'vehicle:read',
      'vehicle:update',
    ])
  })

  it('deduplicates permissions granted by several roles', () => {
    const perms = permissionsOf(userWithRoles(['region:read'], ['region:read']))

    expect([...(perms as ReadonlySet<string>)]).toEqual(['region:read'])
  })

  it('returns an empty set for a user without roles', () => {
    expect([...(permissionsOf(userWithRoles()) as ReadonlySet<string>)]).toEqual([])
  })

  it('returns an empty set when the user is not loaded yet', () => {
    expect([...(permissionsOf(undefined) as ReadonlySet<string>)]).toEqual([])
  })

  it('keeps permission strings the frontend does not know', () => {
    const perms = permissionsOf(userWithRoles(['future_resource:read']))

    expect((perms as ReadonlySet<string>).has('future_resource:read')).toBe(true)
  })
})

describe('satisfies', () => {
  it('accepts when the required permission is present', () => {
    expect(satisfies(permissionsOf(userWithRoles(['region:read'])), ['region:read'])).toBe(true)
  })

  it('rejects when the required permission is missing', () => {
    expect(satisfies(permissionsOf(userWithRoles(['region:read'])), ['vehicle:read'])).toBe(false)
  })

  it('treats a requirement as OR: one of several is enough', () => {
    const perms = permissionsOf(userWithRoles(['sensor:read']))

    expect(satisfies(perms, ['region:read', 'sensor:read'])).toBe(true)
  })

  it('always accepts unrestricted access', () => {
    expect(satisfies(UNRESTRICTED, ['organization:delete'])).toBe(true)
  })

  it('always accepts an empty requirement', () => {
    expect(satisfies(NO_PERMISSIONS, [])).toBe(true)
  })

  it('a read requirement over several resources matches any single read grant', () => {
    const anyRead = readPermissionsOf(resourcesFor([probeResourcesModule()]))
    expect(anyRead).toHaveLength(resourcesFor([probeResourcesModule()]).length)
    expect(satisfies(permissionsOf(userWithRoles(['vehicle:read'])), anyRead)).toBe(true)
    expect(satisfies(permissionsOf(userWithRoles(['vehicle:update'])), anyRead)).toBe(false)
  })
})

describe('resourcesFor', () => {
  it('keeps the module resources out of the core list', () => {
    expect(CORE_RESOURCES).not.toContain('thing')
    expect(CORE_RESOURCES).not.toContain('probe_plan')
    expect(resourcesFor([])).toEqual([...CORE_RESOURCES])
  })

  it('adds the resources of the given manifests', () => {
    expect([...resourcesFor([probeResourcesModule()])].sort()).toEqual(
      [...CORE_RESOURCES, 'probe_plan', 'thing'].sort(),
    )
  })
})
