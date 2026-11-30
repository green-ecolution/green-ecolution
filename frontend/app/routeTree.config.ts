import path from 'node:path'
import type { Config } from '@tanstack/router-plugin'
import { rootRoute } from '@tanstack/virtual-file-routes'
import type { Alias } from 'vite'
import { moduleRouteNodes, type ModuleBuild } from './src/modules/buildConfig'

const SRC = path.resolve(import.meta.dirname, 'src')

/**
 * The committed `routeTree.gen.ts` always holds every module. A selection (`GE_MODULES`
 * set, even to the full list) gets its own git-ignored tree in its place.
 */
export function selectionRouteTree(selection: string | undefined): string | undefined {
  return selection === undefined ? undefined : path.join(SRC, 'routeTree.selection.gen.ts')
}

export function routerConfig(
  builds: readonly ModuleBuild[],
  selectionTree: string | undefined,
): Partial<Config> {
  return {
    target: 'react',
    autoCodeSplitting: true,
    quoteStyle: 'single',
    ...(selectionTree && { generatedRouteTree: selectionTree }),
    // Tests sit next to the routes they cover and export no Route.
    routeFileIgnorePattern: '\\.(test|spec)\\.[jt]sx?$',
    virtualRouteConfig: rootRoute('__root.tsx', moduleRouteNodes(path.join(SRC, 'routes'), builds)),
  }
}

/** Must precede the `@` alias, which would otherwise resolve the committed tree. */
export function routeTreeAliases(selectionTree: string | undefined): Alias[] {
  return selectionTree ? [{ find: /^@\/routeTree\.gen$/, replacement: selectionTree }] : []
}
