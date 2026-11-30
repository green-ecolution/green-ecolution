/// <reference types="node" />
import path from 'node:path'
import { physical, type VirtualRouteNode } from '@tanstack/virtual-file-routes'
import type { Plugin } from 'vite'

const MANIFESTS_ID = 'virtual:module-manifests'
const RESOLVED_MANIFESTS_ID = `\0${MANIFESTS_ID}`

export interface ModuleBuild {
  /** The directory name under `frontend/modules`, which is also the module's key. */
  key: string
  root: string
  /** Relative to `root`; unset for a module that ships no routes. */
  routesDirectory?: string
}

export function moduleRouteNodes(
  routesDir: string,
  modules: readonly ModuleBuild[],
): VirtualRouteNode[] {
  return [
    physical('', '.'),
    ...modules.flatMap(({ root, routesDirectory }) =>
      routesDirectory
        ? [physical('', path.relative(routesDir, path.join(root, routesDirectory)))]
        : [],
    ),
  ]
}

/** Serves `virtual:module-manifests`: the default export lists the manifest of every given build. */
export function moduleRegistry(builds: readonly ModuleBuild[]): Plugin {
  const sorted = [...builds].sort((a, b) => (a.key < b.key ? -1 : a.key > b.key ? 1 : 0))
  const code = [
    ...sorted.map(
      ({ root }, index) =>
        `import m${index} from ${JSON.stringify(path.join(root, 'src/manifest.tsx'))}`,
    ),
    `export default [${sorted.map((_, index) => `m${index}`).join(', ')}]`,
    '',
  ].join('\n')
  return {
    name: 'gec:module-registry',
    resolveId: (id) => (id === MANIFESTS_ID ? RESOLVED_MANIFESTS_ID : undefined),
    load: (id) => (id === RESOLVED_MANIFESTS_ID ? code : undefined),
  }
}
