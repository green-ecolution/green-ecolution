import { describe, expect, it } from 'vitest'
import { createRouter } from '@tanstack/react-router'
import { routeTree } from '@/routeTree.gen'
import { moduleManifests } from '@green-ecolution/module-kit/modules/registry'
import type { DashboardLink, ModuleManifest } from '@green-ecolution/module-kit/modules/types'

interface DeclaredLink extends DashboardLink {
  where: string
}

/** Manifest links are plain strings, so the type checker never holds them against the route tree. */
function declaredLinks(manifest: ModuleManifest): DeclaredLink[] {
  const at = (where: string, link: DashboardLink) => ({
    ...link,
    where: `${manifest.key} ${where}`,
  })
  const { nav, dashboard, statistics, planning, routePermissions } = manifest
  return [
    ...(nav?.links ?? []).map(({ key, to }) => at(`nav ${key}`, { to })),
    ...Object.entries(dashboard?.figures ?? {}).map(([key, { link }]) => at(`figure ${key}`, link)),
    ...Object.entries(dashboard?.attention ?? {}).map(([key, { link }]) =>
      at(`attention ${key}`, link('target-id')),
    ),
    ...(dashboard?.setupStep ? [at('setup step', dashboard.setupStep.link)] : []),
    ...Object.entries(statistics ?? {}).flatMap(([key, { to }]) =>
      to ? [at(`statistic ${key}`, { to })] : [],
    ),
    ...Object.keys(routePermissions ?? {}).map((to) => at('route permission', { to })),
    ...(planning?.stopPickerPaths ?? []).map((to) => at('stop picker', { to })),
  ]
}

const trimmed = (path: string) => (path.length > 1 ? path.replace(/\/$/, '') : path)

describe('module manifest links', () => {
  const router = createRouter({ routeTree, context: {} as never })

  it('resolve to a route of the router, with every path param filled', () => {
    const misses = moduleManifests.flatMap(declaredLinks).flatMap(({ where, to, params }) => {
      const missing = [...to.matchAll(/\$(\w+)/g)]
        .map(([, name]) => name)
        .filter((name) => params?.[name] === undefined)
      if (missing.length > 0) return [`${where}: ${to} lacks ${missing.join(', ')}`]
      const path = to.replace(/\$(\w+)/g, (_, name: string) => params?.[name] ?? '')
      const [, , found] = router.getMatchedRoutes(path)
      return found && trimmed(String(found.fullPath)) === trimmed(to) ? [] : [`${where}: ${to}`]
    })

    expect(misses).toEqual([])
  })
})
