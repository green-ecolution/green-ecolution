import { beforeAll, describe, expect, it } from 'vitest'
import type { TFunction } from 'i18next'
import { getI18n, loadLanguage } from '@green-ecolution/module-kit/lib/i18n/instance'
import {
  CORE_RESOURCES,
  readPermissionsOf,
  resourcesFor,
} from '@green-ecolution/module-kit/lib/auth/permissions'
import {
  areaDefinitionsFor,
  permissionAreasFor,
  unknownPermissions,
} from '@green-ecolution/module-kit/lib/auth/permissionAreas'
import {
  canAccessRoute,
  routePermissionsFor,
} from '@green-ecolution/module-kit/lib/auth/routePermissions'
import { irrigationManifest } from './manifest'

let t: TFunction<'settings'>
let tEn: TFunction<'settings'>
beforeAll(async () => {
  t = getI18n().getFixedT('de', 'settings')
  await loadLanguage('en')
  tEn = getI18n().getFixedT('en', 'settings')
})

const labelOf = (translate: TFunction<'settings'>, resource: string, action: string) =>
  permissionAreasFor(translate, [irrigationManifest])
    .find((area) => area.resource === resource)!
    .actions.find((candidate) => candidate.action === action)!.label

describe('irrigation resources', () => {
  it('stay out of the core list and join it through the manifest', () => {
    expect(CORE_RESOURCES).not.toContain('tree')
    expect(CORE_RESOURCES).not.toContain('tree_cluster')
    expect(CORE_RESOURCES).not.toContain('watering_plan')
    expect([...resourcesFor([irrigationManifest])].sort()).toEqual(
      [...CORE_RESOURCES, 'tree', 'tree_cluster', 'watering_plan'].sort(),
    )
  })

  it('sit in their old places of the permission areas', () => {
    expect(areaDefinitionsFor([irrigationManifest]).map(({ resource }) => resource)).toEqual([
      'tree',
      'tree_cluster',
      'sensor',
      'region',
      'watering_plan',
      'start_point',
      'vehicle',
      'user',
      'organization',
      'role',
      'plugin',
      'setting',
    ])
  })

  it('cover twelve areas with four actions each', () => {
    const areas = permissionAreasFor(t, [irrigationManifest])
    expect(areas).toHaveLength(12)
    for (const area of areas) expect(area.actions).toHaveLength(4)
  })

  it('build the tree permission strings', () => {
    const area = permissionAreasFor(t, [irrigationManifest]).find(
      (candidate) => candidate.resource === 'tree',
    )
    expect(area!.actions.map((action) => action.permission)).toEqual([
      'tree:read',
      'tree:create',
      'tree:update',
      'tree:delete',
    ])
  })

  it('word the tree area', () => {
    const area = permissionAreasFor(t, [irrigationManifest]).find(
      (candidate) => candidate.resource === 'tree',
    )
    expect(area!.label).toBe('Bäume')
    expect(area!.description).toBe('Bäume & Standorte')
    expect(labelOf(t, 'tree', 'read')).toBe('Bäume ansehen')
    expect(labelOf(t, 'tree', 'delete')).toBe('Baum löschen')
  })

  // "Einsatzplan anlegen" already says what the old "Einsatz planen" override said.
  it('compose the watering plan actions without an override', () => {
    expect(labelOf(t, 'watering_plan', 'create')).toBe('Einsatzplan anlegen')
    expect(labelOf(tEn, 'watering_plan', 'create')).toBe('Create watering plan')
    expect(labelOf(t, 'watering_plan', 'read')).toBe('Einsatzpläne ansehen')
    expect(labelOf(t, 'watering_plan', 'update')).toBe('Einsatzplan bearbeiten')
    expect(labelOf(t, 'watering_plan', 'delete')).toBe('Einsatzplan löschen')
  })

  it('are no unknown permissions while the module is registered', () => {
    expect(unknownPermissions(new Set(['tree:read', 'watering_plan:update']), [])).toEqual([
      'tree:read',
      'watering_plan:update',
    ])
    expect(
      unknownPermissions(new Set(['tree:read', 'watering_plan:update']), [irrigationManifest]),
    ).toEqual([])
  })
})

describe('irrigation route permissions', () => {
  const table = routePermissionsFor([irrigationManifest])
  const can = (path: string, ...granted: string[]) => canAccessRoute(path, new Set(granted), table)

  it('guard the irrigation pages', () => {
    expect(table['/trees']).toEqual(['tree:read'])
    expect(table['/treecluster']).toEqual(['tree_cluster:read'])
    expect(table['/evaluations']).toEqual(readPermissionsOf(resourcesFor([irrigationManifest])))
    expect(table['/plans']).toEqual(['watering_plan:read'])
  })

  it('open the map with either tree or cluster read', () => {
    expect(table['/map']).toEqual(['tree:read', 'tree_cluster:read'])
    expect(can('/map', 'tree:read')).toBe(true)
    expect(can('/map', 'tree_cluster:read')).toBe(true)
    expect(can('/map', 'vehicle:update')).toBe(false)
  })

  it('open the evaluations with any read grant', () => {
    expect(can('/evaluations', 'vehicle:read')).toBe(true)
    expect(can('/evaluations', 'vehicle:update')).toBe(false)
  })
})
