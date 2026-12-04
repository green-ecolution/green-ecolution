import { describe, it, expect, beforeAll } from 'vitest'
import type { TFunction } from 'i18next'
import { getI18n } from '@green-ecolution/module-kit/lib/i18n/instance'
import { ensureLanguage } from '@/lib/i18n/load'
import {
  probeResource,
  probeResourcesModule,
} from '@green-ecolution/module-kit/testing/probeManifest'
import { UNRESTRICTED } from '@green-ecolution/module-kit/lib/auth/permissions'
import {
  activeActionCount,
  applyLevel,
  applyLevelWithinGrantable,
  areaDefinitionsFor,
  clampToGrantable,
  isGrantable,
  levelOf,
  permissionAreasFor,
  toggleAction,
  unknownPermissions,
} from '@green-ecolution/module-kit/lib/auth/permissionAreas'

let t: TFunction<'settings'>
let tEn: TFunction<'settings'>
beforeAll(async () => {
  t = getI18n().getFixedT('de', 'settings')
  // The English bundle is loaded lazily on first switch; fixedT('en', …)
  // resolves to raw keys until it's registered.
  await ensureLanguage(getI18n(), 'en')
  tEn = getI18n().getFixedT('en', 'settings')
})

describe('areaDefinitionsFor', () => {
  const order = (manifests: Parameters<typeof areaDefinitionsFor>[0]) =>
    areaDefinitionsFor(manifests).map((definition) => definition.resource)

  it('lists the core resources only when no module is active', () => {
    expect(order([])).toEqual([
      'sensor',
      'region',
      'start_point',
      'vehicle',
      'user',
      'organization',
      'role',
      'plugin',
      'setting',
    ])
  })

  it('puts the module resources at the head of their group', () => {
    expect(order([probeResourcesModule()])).toEqual([
      'thing',
      'sensor',
      'region',
      'probe_plan',
      'start_point',
      'vehicle',
      'user',
      'organization',
      'role',
      'plugin',
      'setting',
    ])
  })
})

describe('permissionAreasFor', () => {
  it('hides the rows of modules that are not active', () => {
    const resources = permissionAreasFor(t, []).map((area) => area.resource)
    expect(resources).toHaveLength(9)
    expect(resources).not.toContain('thing')
    expect(resources).not.toContain('probe_plan')
  })

  it('covers the core and the module resources with four actions each', () => {
    const areas = permissionAreasFor(t, [probeResourcesModule()])
    expect(areas).toHaveLength(11)
    for (const area of areas) {
      expect(area.actions).toHaveLength(4)
    }
  })

  it('labels the organization actions without the word Untereinheit', () => {
    const area = permissionAreasFor(t, [probeResourcesModule()]).find(
      (candidate) => candidate.resource === 'organization',
    )
    const text = area!.actions.map((action) => `${action.label} ${action.hint}`).join(' ')
    expect(text).not.toMatch(/Untereinheit/)
    expect(area!.actions.map((action) => action.label)).toEqual([
      'Organisation ansehen',
      'Organisation anlegen',
      'Organisation bearbeiten',
      'Organisation löschen',
    ])
  })

  it('builds the permission string from resource and action', () => {
    const area = permissionAreasFor(t, [probeResourcesModule()]).find(
      (candidate) => candidate.resource === probeResource('thing'),
    )
    expect(area!.actions.map((action) => action.permission)).toEqual([
      'thing:read',
      'thing:create',
      'thing:update',
      'thing:delete',
    ])
  })

  it('takes the texts of a module resource from where its manifest points', () => {
    const area = permissionAreasFor(t, [probeResourcesModule()]).find(
      (candidate) => candidate.resource === probeResource('thing'),
    )
    expect(area!.label).toBe('Dinge')
    expect(area!.description).toBe('Dinge & Orte')
    expect(area!.actions.map((action) => action.hint)).toEqual([
      'Dinge einsehen',
      'Ding erfassen',
      'Ding ändern',
      'Ding entfernen',
    ])
  })

  // These pin the two user label overrides. Only the delete one restores a
  // distinction the generic verb would flatten (removing access vs. deleting a
  // person); the create one matches the composed form, because the permission
  // creates the account. A plan resource's create is deliberately not
  // overridden — see the next test.
  it('overrides the two cells the generic verbs would flatten', () => {
    const labelOf = (t: TFunction<'settings'>, resource: string, action: string) =>
      permissionAreasFor(t, [])
        .find((area) => area.resource === resource)!
        .actions.find((candidate) => candidate.action === action)!.label

    expect(labelOf(t, 'user', 'create')).toBe('Mitarbeitende anlegen')
    expect(labelOf(t, 'user', 'delete')).toBe('Mitarbeitende entfernen')

    expect(labelOf(tEn, 'user', 'create')).toBe('Create members')
    expect(labelOf(tEn, 'user', 'delete')).toBe('Remove members')
  })

  it('composes the create of a module resource like the other cells', () => {
    const labelOf = (t: TFunction<'settings'>, resource: string, action: string) =>
      permissionAreasFor(t, [probeResourcesModule()])
        .find((area) => area.resource === resource)!
        .actions.find((candidate) => candidate.action === action)!.label

    expect(labelOf(t, 'probe_plan', 'create')).toBe('Prüfplan anlegen')
    expect(labelOf(tEn, 'probe_plan', 'create')).toBe('Create Prüfplan')
  })

  it('still composes the other user and module actions', () => {
    const labelOf = (resource: string, action: string) =>
      permissionAreasFor(t, [probeResourcesModule()])
        .find((area) => area.resource === resource)!
        .actions.find((candidate) => candidate.action === action)!.label

    expect(labelOf('user', 'read')).toBe('Mitarbeitende ansehen')
    expect(labelOf('user', 'update')).toBe('Mitarbeitende bearbeiten')
    expect(labelOf('probe_plan', 'read')).toBe('Prüfpläne ansehen')
    expect(labelOf('probe_plan', 'update')).toBe('Prüfplan bearbeiten')
    expect(labelOf('probe_plan', 'delete')).toBe('Prüfplan löschen')
  })
})

describe('levelOf', () => {
  it('maps the four presets', () => {
    expect(levelOf('vehicle', new Set())).toBe('none')
    expect(levelOf('vehicle', new Set(['vehicle:read']))).toBe('view')
    expect(levelOf('vehicle', new Set(['vehicle:read', 'vehicle:create', 'vehicle:update']))).toBe(
      'edit',
    )
    expect(
      levelOf(
        'vehicle',
        new Set(['vehicle:read', 'vehicle:create', 'vehicle:update', 'vehicle:delete']),
      ),
    ).toBe('manage')
  })

  it('reports custom when the set matches no preset', () => {
    expect(levelOf('vehicle', new Set(['vehicle:read', 'vehicle:delete']))).toBe('custom')
    expect(levelOf('vehicle', new Set(['vehicle:create']))).toBe('custom')
  })

  it('ignores permissions of other resources', () => {
    expect(levelOf('vehicle', new Set(['sensor:read', 'sensor:delete', 'vehicle:read']))).toBe(
      'view',
    )
  })
})

describe('applyLevel', () => {
  it('replaces only the actions of the given resource', () => {
    const before = new Set(['vehicle:read', 'vehicle:delete', 'sensor:read'])
    const after = applyLevel(before, 'vehicle', 'edit')
    expect([...after].sort()).toEqual([
      'sensor:read',
      'vehicle:create',
      'vehicle:read',
      'vehicle:update',
    ])
  })

  it('clears the resource on level none', () => {
    const after = applyLevel(new Set(['vehicle:read', 'sensor:read']), 'vehicle', 'none')
    expect([...after]).toEqual(['sensor:read'])
  })

  it('does not mutate the input', () => {
    const before = new Set(['vehicle:read'])
    applyLevel(before, 'vehicle', 'manage')
    expect([...before]).toEqual(['vehicle:read'])
  })
})

describe('applyLevelWithinGrantable', () => {
  it('does not add a non-grantable action from a preset', () => {
    const after = applyLevelWithinGrantable(
      new Set(),
      'vehicle',
      'manage',
      new Set(['vehicle:read']),
    )
    expect([...after].sort()).toEqual(['vehicle:read'])
  })

  it('preserves a pre-existing non-grantable action across a preset click', () => {
    const before = new Set(['vehicle:delete'])
    const after = applyLevelWithinGrantable(before, 'vehicle', 'view', new Set(['vehicle:read']))
    expect([...after].sort()).toEqual(['vehicle:delete', 'vehicle:read'])
  })

  it('equals plain applyLevel when unrestricted', () => {
    const before = new Set(['vehicle:read', 'vehicle:delete', 'sensor:read'])
    expect([...applyLevelWithinGrantable(before, 'vehicle', 'edit', UNRESTRICTED)].sort()).toEqual(
      [...applyLevel(before, 'vehicle', 'edit')].sort(),
    )
  })

  it('moves grantable actions per preset', () => {
    const grantable = new Set(['vehicle:read', 'vehicle:create', 'vehicle:update'])
    const after = applyLevelWithinGrantable(new Set(['vehicle:read']), 'vehicle', 'edit', grantable)
    expect([...after].sort()).toEqual(['vehicle:create', 'vehicle:read', 'vehicle:update'])
    const back = applyLevelWithinGrantable(after, 'vehicle', 'view', grantable)
    expect([...back].sort()).toEqual(['vehicle:read'])
  })

  it('does not mutate the input', () => {
    const before = new Set(['vehicle:read'])
    applyLevelWithinGrantable(before, 'vehicle', 'manage', UNRESTRICTED)
    expect([...before]).toEqual(['vehicle:read'])
  })
})

describe('toggleAction', () => {
  it('adds a missing permission and removes a present one', () => {
    expect([...toggleAction(new Set(), 'vehicle:read')]).toEqual(['vehicle:read'])
    expect([...toggleAction(new Set(['vehicle:read']), 'vehicle:read')]).toEqual([])
  })
})

describe('unknownPermissions', () => {
  it('lists entries outside the known catalog', () => {
    expect(
      unknownPermissions(new Set(['thing:read', 'report:export', 'x:y']), [probeResourcesModule()]),
    ).toEqual(['report:export', 'x:y'])
  })

  it('does not report the resources of a registered module as unknown', () => {
    expect(unknownPermissions(new Set(['thing:read', 'probe_plan:update']), [])).toEqual([
      'probe_plan:update',
      'thing:read',
    ])
    expect(
      unknownPermissions(new Set(['thing:read', 'probe_plan:update']), [probeResourcesModule()]),
    ).toEqual([])
  })

  it('survives a round trip through applyLevel', () => {
    const before = new Set(['report:export', 'vehicle:read'])
    const after = applyLevel(before, 'vehicle', 'manage')
    expect(after.has('report:export')).toBe(true)
  })
})

describe('isGrantable', () => {
  it('allows everything when unrestricted', () => {
    expect(isGrantable('vehicle:delete', UNRESTRICTED)).toBe(true)
  })

  it('checks membership otherwise', () => {
    expect(isGrantable('vehicle:delete', new Set(['vehicle:read']))).toBe(false)
    expect(isGrantable('vehicle:read', new Set(['vehicle:read']))).toBe(true)
  })
})

describe('clampToGrantable', () => {
  it('drops permissions the caller does not hold and reports them', () => {
    const result = clampToGrantable(
      new Set(['vehicle:read', 'vehicle:delete', 'role:create']),
      new Set(['vehicle:read']),
    )
    expect([...result.permissions]).toEqual(['vehicle:read'])
    expect(result.removed).toEqual(['role:create', 'vehicle:delete'])
  })

  it('keeps everything when unrestricted', () => {
    const result = clampToGrantable(new Set(['vehicle:delete']), UNRESTRICTED)
    expect([...result.permissions]).toEqual(['vehicle:delete'])
    expect(result.removed).toEqual([])
  })

  it('counts the number of removed permissions for the notice', () => {
    const result = clampToGrantable(new Set(['a:b', 'c:d']), new Set())
    expect(result.removed).toHaveLength(2)
  })
})

describe('activeActionCount', () => {
  it('counts only the given resource', () => {
    expect(
      activeActionCount('vehicle', new Set(['vehicle:read', 'vehicle:update', 'sensor:read'])),
    ).toBe(2)
  })
})
