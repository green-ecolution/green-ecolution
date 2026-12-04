import { use } from 'react'
import type { TownModuleParts } from '@green-ecolution/module-kit/components/town/types'
import type { ModuleManifest, ModuleTown } from '@green-ecolution/module-kit/modules/types'

// One load per module for the whole visit: `use` needs the same promise on every render.
const loads = new WeakMap<ModuleTown, Promise<TownModuleParts | null>>()

function load(key: string, town: ModuleTown): Promise<TownModuleParts | null> {
  let pending = loads.get(town)
  if (!pending) {
    pending = town.load().catch((error: unknown) => {
      console.error(`Town parts of module ${key} failed to load:`, error)
      return null
    })
    loads.set(town, pending)
  }
  return pending
}

/**
 * The town parts of every module that brings some, by module key. Suspends
 * until each has loaded; a module whose load fails is left out.
 */
export function useTownParts(
  manifests: readonly ModuleManifest[],
): Readonly<Record<string, TownModuleParts>> {
  const parts: Record<string, TownModuleParts> = {}
  for (const { key, dashboard } of manifests) {
    const town = dashboard?.setupStep?.town
    if (!town) continue
    const loaded = use(load(key, town))
    if (loaded) parts[key] = loaded
  }
  return parts
}
