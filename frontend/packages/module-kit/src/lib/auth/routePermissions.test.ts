import { describe, it, expect } from 'vitest'
import { z } from 'zod'
import {
  NO_PERMISSIONS,
  UNRESTRICTED,
  readPermissionsOf,
  resourcesFor,
  type Permissions,
} from './permissions'
import {
  CORE_ROUTE_PERMISSIONS,
  canAccessRoute as canAccessRouteIn,
  mapPermissionsFor,
  routePermissionsFor,
  visibleNavSections as visibleNavSectionsIn,
} from './routePermissions'
import type { ModuleManifest, ModuleMap } from '../../modules/types'
import { probeManifest } from '../../testing/planningManifest'
import { probeModule, probePermission, probeResourcesModule } from '../../testing/probeManifest'

const perms = (...granted: string[]): Permissions => new Set(granted)

const mapOf = (permissions: ModuleMap['permissions']): ModuleMap => ({
  permissions,
  searchSchema: z.object({}),
  interactiveLayerIds: [],
  Overview: () => null,
})

const thingRead = probePermission('thing', 'read')
const groupRead = probePermission('group', 'read')
const thingsResources = probeResourcesModule().resources
const thingsModule: ModuleManifest = {
  ...probeManifest('alpha'),
  resources: thingsResources,
  routePermissions: {
    '/things': [thingRead],
    '/groups': [groupRead],
    '/report': readPermissionsOf(resourcesFor([probeResourcesModule()])),
  },
  map: mapOf([thingRead, groupRead]),
}

const thingsTable = routePermissionsFor([thingsModule])
const canAccessRoute = (path: unknown, granted: Permissions) =>
  canAccessRouteIn(path, granted, thingsTable)
const visibleNavSections = <S extends { links: readonly { to?: unknown }[] }>(
  sections: readonly S[],
  granted: Permissions,
) => visibleNavSectionsIn(sections, granted, thingsTable)

describe('CORE_ROUTE_PERMISSIONS', () => {
  it('carries no module route', () => {
    expect(Object.keys(CORE_ROUTE_PERMISSIONS).sort()).toEqual([
      '/admin',
      '/sensors',
      '/settings/organization/$orgId',
      '/settings/organization/$orgId/members',
      '/settings/organization/$orgId/plugins',
      '/vehicles',
    ])
  })
})

describe('routePermissionsFor', () => {
  const probe = probeModule('probe', { routePermissions: { '/probe': ['sensor:read'] } })

  it('adds the routes of the given manifests to the core table', () => {
    const table = routePermissionsFor([probe])
    expect(table['/probe']).toEqual(['sensor:read'])
    expect(table['/vehicles']).toEqual(['vehicle:read'])
  })

  it('leaves module routes out when no manifest is active', () => {
    const table = routePermissionsFor([])
    expect(Object.keys(table).sort()).toEqual(Object.keys(CORE_ROUTE_PERMISSIONS).sort())
    expect(table['/things']).toBeUndefined()
    expect(table['/plans']).toBeUndefined()
  })

  it('takes the routes of a module from its manifest', () => {
    expect(thingsTable['/things']).toEqual([thingRead])
    expect(thingsTable['/groups']).toEqual([groupRead])
    expect(thingsTable['/report']).toEqual(readPermissionsOf(resourcesFor([thingsModule])))
  })

  it('guards the plans with the plan resource of the active modules', () => {
    expect(thingsTable['/plans']).toEqual([probePermission('probe_plan', 'read')])
  })

  it('opens the plans only for a module that can plan', () => {
    const operationsOnly: ModuleManifest = {
      ...probe,
      resources: [
        { key: 'vehicle', area: 'operations', textsKey: 'settings:permission.resource.vehicle' },
      ],
    }
    expect(routePermissionsFor([operationsOnly])['/plans']).toBeUndefined()
    expect(
      routePermissionsFor([probeManifest('beta', { planResource: 'sensor' })])['/plans'],
    ).toEqual(['sensor:read'])
  })

  it('does not apply a route requirement of an inactive module', () => {
    expect(canAccessRouteIn('/probe', perms('vehicle:read'), routePermissionsFor([]))).toBe(true)
    expect(canAccessRouteIn('/probe', perms('vehicle:read'), routePermissionsFor([probe]))).toBe(
      false,
    )
  })
})

describe('mapPermissionsFor', () => {
  const withMap = (key: string, permissions: ModuleMap['permissions']): ModuleManifest =>
    probeModule(key, { map: mapOf(permissions) })

  it('unites the map requirements of the given manifests without duplicates', () => {
    expect(
      mapPermissionsFor([
        withMap('alpha', ['sensor:read', 'vehicle:read']),
        withMap('beta', ['vehicle:read', 'region:read']),
      ]),
    ).toEqual(['sensor:read', 'vehicle:read', 'region:read'])
  })

  it('asks for the map what the active module asks', () => {
    expect(thingsTable['/map']).toEqual([thingRead, groupRead])
  })

  it('takes the map requirement from the active manifests only', () => {
    const table = routePermissionsFor([withMap('alpha', ['sensor:read'])])
    expect(table['/map']).toEqual(['sensor:read'])
  })

  it('leaves the map open when no active manifest contributes to it', () => {
    expect(routePermissionsFor([])['/map']).toBeUndefined()
    expect(canAccessRouteIn('/map', NO_PERMISSIONS, routePermissionsFor([]))).toBe(true)
  })
})

describe('canAccessRoute', () => {
  it('allows a mapped route when the permission is granted', () => {
    expect(canAccessRoute('/things', perms('thing:read'))).toBe(true)
  })

  it('denies a mapped route when the permission is missing', () => {
    expect(canAccessRoute('/things', perms('vehicle:read'))).toBe(false)
  })

  it('allows the map with any of the read grants the module asks for', () => {
    expect(canAccessRoute('/map', perms('thing:read'))).toBe(true)
    expect(canAccessRoute('/map', perms('group:read'))).toBe(true)
    expect(canAccessRoute('/map', perms('vehicle:update'))).toBe(false)
  })

  it('allows a route guarded by every read grant with any of them', () => {
    expect(canAccessRoute('/report', perms('vehicle:read'))).toBe(true)
    expect(canAccessRoute('/report', perms('vehicle:update'))).toBe(false)
  })

  it('treats unmapped routes as open', () => {
    expect(canAccessRoute('/dashboard', NO_PERMISSIONS)).toBe(true)
    expect(canAccessRoute('/settings', NO_PERMISSIONS)).toBe(true)
    expect(canAccessRoute('/profile', NO_PERMISSIONS)).toBe(true)
    expect(canAccessRoute('/info', NO_PERMISSIONS)).toBe(true)
  })

  it('treats a missing or non-string target as open', () => {
    expect(canAccessRoute(undefined, NO_PERMISSIONS)).toBe(true)
  })

  it('allows everything for unrestricted access', () => {
    expect(canAccessRoute('/settings/organization/$orgId/members', UNRESTRICTED)).toBe(true)
  })

  it('leaves the settings entry open; it opens the first section the user may see', () => {
    expect(canAccessRoute('/settings/organization', NO_PERMISSIONS)).toBe(true)
  })

  it('guards the organization entry with organization:read', () => {
    expect(canAccessRoute('/settings/organization/$orgId', new Set(['user:read']))).toBe(false)
    expect(canAccessRoute('/settings/organization/$orgId', new Set(['organization:read']))).toBe(
      true,
    )
  })

  it('guards the members entry with user:read, which the members page requires', () => {
    expect(canAccessRoute('/settings/organization/$orgId/members', new Set(['role:read']))).toBe(
      false,
    )
    expect(canAccessRoute('/settings/organization/$orgId/members', new Set(['user:read']))).toBe(
      true,
    )
  })

  it('guards the plugins entry with plugin:read', () => {
    expect(canAccessRoute('/settings/organization/$orgId/plugins', new Set(['user:read']))).toBe(
      false,
    )
    expect(canAccessRoute('/settings/organization/$orgId/plugins', new Set(['plugin:read']))).toBe(
      true,
    )
  })
})

describe('visibleNavSections', () => {
  const sections = [
    {
      id: 1,
      headline: 'Grünflächen',
      links: [
        { key: 'map', to: '/map' },
        { key: 'things', to: '/things' },
        { key: 'groups', to: '/groups' },
      ],
    },
    {
      id: 2,
      headline: 'Planung',
      links: [
        { key: 'plans', to: '/plans' },
        { key: 'vehicles', to: '/vehicles' },
      ],
    },
  ]

  it('keeps only the links the user may reach', () => {
    const visible = visibleNavSections(sections, perms('thing:read'))

    expect(visible).toHaveLength(1)
    expect(visible[0].links.map((link) => link.key)).toEqual(['map', 'things'])
  })

  it('drops sections that end up without links so no empty headline remains', () => {
    const visible = visibleNavSections(sections, perms('vehicle:read'))

    expect(visible.map((section) => section.headline)).toEqual(['Planung'])
    expect(visible[0].links.map((link) => link.key)).toEqual(['vehicles'])
  })

  it('keeps everything for unrestricted access', () => {
    expect(visibleNavSections(sections, UNRESTRICTED)).toEqual(sections)
  })

  it('returns no section for a user without any grant', () => {
    expect(visibleNavSections(sections, NO_PERMISSIONS)).toEqual([])
  })

  it('does not mutate the input', () => {
    visibleNavSections(sections, NO_PERMISSIONS)

    expect(sections[0].links).toHaveLength(3)
  })
})
