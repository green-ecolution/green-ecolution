import { use, useEffect } from 'react'
import type { TownModuleParts } from '@green-ecolution/module-kit/components/town/types'
import type { ModuleManifest, ModuleTown } from '@green-ecolution/module-kit/modules/types'

// One load per module: `use` needs the same promise on every render.
const loads = new WeakMap<ModuleTown, Promise<TownModuleParts | null>>()
// Kept for the mount that saw them fail, which would otherwise load again on every render.
const failed = new Set<ModuleTown>()

function load(key: string, town: ModuleTown): Promise<TownModuleParts | null> {
  let pending = loads.get(town)
  if (!pending) {
    pending = town.load().catch((error: unknown) => {
      console.error(`Town parts of module ${key} failed to load:`, error)
      failed.add(town)
      return null
    })
    loads.set(town, pending)
  }
  return pending
}

function forgetFailedLoads() {
  failed.forEach((town) => loads.delete(town))
  failed.clear()
}

/**
 * The town parts of every module that brings some, by module key. Suspends
 * until each has loaded; a module whose load fails is left out, and the next
 * mount tries it again.
 */
export function useTownParts(
  manifests: readonly ModuleManifest[],
): Readonly<Record<string, TownModuleParts>> {
  useEffect(() => forgetFailedLoads, [])
  const parts: Record<string, TownModuleParts> = {}
  for (const { key, dashboard } of manifests) {
    const town = dashboard?.setupStep?.town
    if (!town) continue
    const loaded = use(load(key, town))
    if (loaded) parts[key] = loaded
  }
  return parts
}
