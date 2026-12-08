import { use, useEffect } from 'react'
import type { TownModuleParts } from '@green-ecolution/module-kit/components/town/types'
import type { ModuleManifest, ObjectContribution } from '@green-ecolution/module-kit/modules/types'

type Loader<T> = () => Promise<T>

// One load per loader: `use` needs the same promise on every render.
const loads = new WeakMap<Loader<unknown>, Promise<unknown>>()
// Kept for the mount that saw them fail, which would otherwise load again on every render.
const failed = new Set<Loader<unknown>>()

function load<T>(key: string, loader: Loader<T>): Promise<T | null> {
  let pending = loads.get(loader) as Promise<T | null> | undefined
  if (!pending) {
    pending = loader().catch((error: unknown) => {
      console.error(`Town parts of module ${key} failed to load:`, error)
      failed.add(loader)
      return null
    })
    loads.set(loader, pending)
  }
  return pending
}

function forgetFailedLoads() {
  failed.forEach((loader) => loads.delete(loader))
  failed.clear()
}

/** The first active task building on the inventory that brings a vehicle for its objects. */
function contributedTown(
  manifests: readonly ModuleManifest[],
  inventory: string,
): ObjectContribution['town'] {
  const tasks = manifests
    .filter(({ kind }) => kind.type === 'task' && kind.buildsOn === inventory)
    .sort((a, b) => a.order - b.order || a.key.localeCompare(b.key))
  for (const { objectContributions } of tasks) {
    const town = objectContributions?.find((contribution) => contribution.town)?.town
    if (town) return town
  }
  return undefined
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
  for (const { key, dashboard, kind } of manifests) {
    const town = dashboard?.setupStep?.town
    if (!town) continue
    const loaded = use(load(key, town.load))
    if (!loaded) continue
    const contributed = kind.type === 'inventory' ? contributedTown(manifests, key) : undefined
    const extra = contributed ? use(load(key, contributed)) : null
    parts[key] = { ...extra, ...loaded }
  }
  return parts
}
