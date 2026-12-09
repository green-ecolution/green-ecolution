import { readFileSync } from 'node:fs'
import path from 'node:path'
import { createRouter } from '@tanstack/react-router'
import { describe, expect, it } from 'vitest'
import { routeTree } from '@/routeTree.gen'
import { chapterForRoute, normaliseRoute } from './contextHelp'
import { handbookIndex } from './index'

const declaredRoutes = () =>
  Object.values(handbookIndex.chapters).flatMap((chapter) =>
    chapter.routes.map((route) => ({ chapter: chapter.slug, module: chapter.module, route })),
  )

/**
 * The committed tree of the full build, read as text: importing it would load the route
 * files of modules a `GE_MODULES` selection leaves out.
 */
const fullRouteTreeSource = () =>
  readFileSync(path.resolve(import.meta.dirname, '../../routeTree.gen.ts'), 'utf8')

const fullBuildRoutes = (): Set<string> =>
  new Set(
    [...fullRouteTreeSource().matchAll(/fullPath: '([^']*)'/g)].map(([, fullPath]) =>
      normaliseRoute(fullPath),
    ),
  )

/** Routes of the full build that only a module package provides. */
const moduleOnlyRoutes = (): Set<string> => {
  const source = fullRouteTreeSource()
  const importPaths = new Map(
    [...source.matchAll(/import \{ Route as (\w+) \} from '([^']+)'/g)].map(
      ([, name, from]) => [name, from] as const,
    ),
  )
  const coreRoutes = new Set<string>()
  const moduleRoutes = new Set<string>()
  for (const [, fullPath, imported] of source.matchAll(
    /fullPath: '([^']*)'\s+preLoaderRoute: typeof (\w+)/g,
  )) {
    const fromModule = importPaths.get(imported)?.includes('/modules/') ?? false
    ;(fromModule ? moduleRoutes : coreRoutes).add(normaliseRoute(fullPath))
  }
  return new Set([...moduleRoutes].filter((route) => !coreRoutes.has(route)))
}

/** Every path the router itself can hand a match, index routes included. */
const routerFullPaths = (): string[] => {
  const router = createRouter({ routeTree, context: {} as never })
  const routes = Object.values(router.routesById) as { fullPath?: string }[]
  return routes
    .map((route) => route.fullPath)
    .filter((fullPath): fullPath is string => Boolean(fullPath))
}

describe('chapterForRoute', () => {
  it('maps a declared route to its chapter', () => {
    expect(chapterForRoute('/')).toBe('introduction')
  })

  it('maps the trailing-slash form a router match carries', () => {
    expect(chapterForRoute('/vehicles/')).toBe('vehicles')
  })

  it('maps a parameterised route', () => {
    expect(chapterForRoute('/vehicles/$vehicleId/')).toBe('vehicles')
  })

  it('maps a nested route', () => {
    expect(chapterForRoute('/settings/organization/$orgId/members/')).toBe('settings-team')
    expect(chapterForRoute('/settings/organization/$orgId')).toBe('settings-organization')
    expect(chapterForRoute('/settings/organization/$orgId/structure')).toBe('settings-structure')
    expect(chapterForRoute('/settings/organization/$orgId/areas')).toBe('settings-areas')
    expect(chapterForRoute('/settings/notifications')).toBe('settings-profile')
  })

  it('returns null for a route no chapter claims', () => {
    expect(chapterForRoute('/debug')).toBeNull()
  })

  it('maps the namespaced irrigation routes to their chapters', () => {
    expect(chapterForRoute('/irrigation/clusters')).toBe('treecluster')
    expect(chapterForRoute('/irrigation/clusters/$clusterId/')).toBe('treecluster')
    expect(chapterForRoute('/map/irrigation/clusters/new/')).toBe('treecluster')
    expect(chapterForRoute('/irrigation/evaluation/')).toBe('evaluations')
  })

  it('no longer maps the pre-namespace irrigation routes', () => {
    expect(chapterForRoute('/treecluster')).toBeNull()
    expect(chapterForRoute('/treecluster/$treeclusterId')).toBeNull()
    expect(chapterForRoute('/evaluations')).toBeNull()
    expect(chapterForRoute('/map/treecluster/new')).toBeNull()
  })

  it('returns null without a route', () => {
    expect(chapterForRoute(undefined)).toBeNull()
  })
})

describe('chapter route declarations', () => {
  it('only references routes that exist in the router', () => {
    const known = new Set(routerFullPaths().map(normaliseRoute))
    const leftOut = new Set([...fullBuildRoutes()].filter((route) => !known.has(route)))

    const unknown = declaredRoutes()
      .map(({ chapter, route }) => ({ chapter, route: normaliseRoute(route) }))
      .filter(({ route }) => !known.has(route) && !leftOut.has(route))

    expect(unknown).toEqual([])
  })

  it('lets only module chapters claim routes a module provides', () => {
    const moduleRoutes = moduleOnlyRoutes()
    expect(moduleRoutes.size).toBeGreaterThan(0)

    const coreClaims = declaredRoutes()
      .filter(({ module }) => module === undefined)
      .map(({ chapter, route }) => ({ chapter, route: normaliseRoute(route) }))
      .filter(({ route }) => moduleRoutes.has(route))

    expect(coreClaims).toEqual([])
  })

  it('resolves every declared route in the form the router hands the link', () => {
    const byRoute = new Map<string, string[]>()
    for (const fullPath of routerFullPaths()) {
      const key = normaliseRoute(fullPath)
      byRoute.set(key, [...(byRoute.get(key) ?? []), fullPath])
    }

    const misses = declaredRoutes().flatMap(({ chapter, route }) =>
      (byRoute.get(normaliseRoute(route)) ?? []).flatMap((fullPath) =>
        chapterForRoute(fullPath) === chapter
          ? []
          : [`${fullPath} resolved to ${chapterForRoute(fullPath)}, expected ${chapter}`],
      ),
    )

    expect(misses).toEqual([])
  })

  it('never lets two chapters claim the same route', () => {
    const seen = new Map<string, string>()
    const clashes: string[] = []

    for (const chapter of Object.values(handbookIndex.chapters)) {
      for (const route of chapter.routes) {
        const key = normaliseRoute(route)
        const owner = seen.get(key)
        if (owner) clashes.push(`${key}: ${owner} and ${chapter.slug}`)
        else seen.set(key, chapter.slug)
      }
    }

    expect(clashes).toEqual([])
  })
})
