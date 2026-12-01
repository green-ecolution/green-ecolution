import { existsSync, readdirSync } from 'node:fs'
import path from 'node:path'
import type { ModuleBuild } from './src/modules/buildConfig'

const ROUTES_DIRECTORY = 'src/routes'

/** A module package is a directory that holds `src/manifest.tsx`. */
export function discoverModules(modulesDir: string): ModuleBuild[] {
  return readdirSync(modulesDir, { withFileTypes: true })
    .filter((entry) => entry.isDirectory())
    .map((entry) => ({ key: entry.name, root: path.join(modulesDir, entry.name) }))
    .filter(({ root }) => existsSync(path.join(root, 'src/manifest.tsx')))
    .map((build) =>
      existsSync(path.join(build.root, ROUTES_DIRECTORY))
        ? { ...build, routesDirectory: ROUTES_DIRECTORY }
        : build,
    )
    .sort((a, b) => (a.key < b.key ? -1 : a.key > b.key ? 1 : 0))
}

/** `GE_MODULES` unset takes every module, empty takes none, else a comma separated list of keys. */
export function selectModules(found: ModuleBuild[], env: string | undefined): ModuleBuild[] {
  if (env === undefined) return found
  const keys = env
    .split(',')
    .map((key) => key.trim())
    .filter((key) => key !== '')
  const unknown = keys.find((key) => !found.some((build) => build.key === key))
  if (unknown !== undefined) throw new Error(`GE_MODULES names unknown module "${unknown}"`)
  return found.filter((build) => keys.includes(build.key))
}

export const MODULE_BUILDS: readonly ModuleBuild[] = selectModules(
  discoverModules(path.resolve(import.meta.dirname, '../modules')),
  process.env.GE_MODULES,
)
