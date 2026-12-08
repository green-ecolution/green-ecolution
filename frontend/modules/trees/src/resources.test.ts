import { describe, expect, it } from 'vitest'
import { getI18n } from '@green-ecolution/module-kit/lib/i18n/instance'
import { CORE_RESOURCES, resourcesFor } from '@green-ecolution/module-kit/lib/auth/permissions'
import {
  permissionAreasFor,
  unknownPermissions,
} from '@green-ecolution/module-kit/lib/auth/permissionAreas'
import {
  canAccessRoute,
  routePermissionsFor,
} from '@green-ecolution/module-kit/lib/auth/routePermissions'
import { treesManifest } from './manifest'

describe('trees resources', () => {
  it('stay out of the core list and join it through the manifest', () => {
    expect(CORE_RESOURCES).not.toContain('tree')
    expect([...resourcesFor([treesManifest])].sort()).toEqual([...CORE_RESOURCES, 'tree'].sort())
  })

  it('build and word the tree permissions', () => {
    const t = getI18n().getFixedT('de', 'settings')
    const area = permissionAreasFor(t, [treesManifest]).find(
      (candidate) => candidate.resource === 'tree',
    )!
    expect(area.actions.map(({ permission }) => permission)).toEqual([
      'tree:read',
      'tree:create',
      'tree:update',
      'tree:delete',
    ])
    expect(area.label).toBe('Bäume')
    expect(area.description).toBe('Bäume & Standorte')
  })

  it('are no unknown permissions while the module is registered', () => {
    expect(unknownPermissions(new Set(['tree:read']), [])).toEqual(['tree:read'])
    expect(unknownPermissions(new Set(['tree:read']), [treesManifest])).toEqual([])
  })
})

describe('trees route permissions', () => {
  const table = routePermissionsFor([treesManifest])
  const can = (path: string, ...granted: string[]) => canAccessRoute(path, new Set(granted), table)

  it('guard the tree list and the map', () => {
    expect(table['/trees']).toEqual(['tree:read'])
    expect(can('/trees', 'tree:read')).toBe(true)
    expect(can('/map', 'tree:read')).toBe(true)
    expect(can('/map', 'vehicle:read')).toBe(false)
  })
})
