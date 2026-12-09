import {
  useQueryClient,
  useSuspenseQuery,
  type QueryClient,
  type QueryKey,
} from '@tanstack/react-query'
import { modulesQuery } from '../api/queries'
import { activeManifestsFrom } from './activeModules'
import { moduleManifests, sortManifests } from './registry'
import type { ModuleManifest, ObjectContribution } from './types'

export { defineObjectContribution } from './defineObjectContribution'

export interface ObjectRef {
  module: string
  kind: string
}

export interface ContributionEntry {
  manifest: ModuleManifest
  contribution: ObjectContribution
}

export function contributionsFor(
  manifests: readonly ModuleManifest[],
  activeKeys: ReadonlySet<string>,
  object: ObjectRef,
): ContributionEntry[] {
  return sortManifests(manifests).flatMap((manifest) => {
    if (!activeKeys.has(manifest.key)) return []
    if (manifest.kind.type !== 'task' || manifest.kind.buildsOn !== object.module) return []
    return (manifest.objectContributions ?? [])
      .filter(({ kind }) => kind === object.kind)
      .map((contribution) => ({ manifest, contribution }))
  })
}

export function useObjectContributions(object: ObjectRef): ContributionEntry[] {
  const { data } = useSuspenseQuery(modulesQuery())
  const active = activeManifestsFrom(moduleManifests, data)
  return contributionsFor(moduleManifests, new Set(active.map(({ key }) => key)), object)
}

/** For a loader, which has no hooks; it runs after the module guard, which has the modules in the cache. */
export function cachedObjectContributions(
  queryClient: QueryClient,
  object: ObjectRef,
): ContributionEntry[] {
  const modules = queryClient.getQueryData(modulesQuery().queryKey)
  if (!modules) return []
  const active = activeManifestsFrom(moduleManifests, modules)
  return contributionsFor(moduleManifests, new Set(active.map(({ key }) => key)), object)
}

/** What the active tasks name in `invalidates`; an inventory adds it to its own keys after a change. */
export function contributedInvalidations(queryClient: QueryClient, object: ObjectRef): QueryKey[] {
  return cachedObjectContributions(queryClient, object).flatMap(({ contribution }) => [
    ...(contribution.invalidates ?? []),
  ])
}

export function useContributedInvalidations(object: ObjectRef): QueryKey[] {
  return contributedInvalidations(useQueryClient(), object)
}
