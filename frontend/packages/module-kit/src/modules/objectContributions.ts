import { useSuspenseQuery } from '@tanstack/react-query'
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
