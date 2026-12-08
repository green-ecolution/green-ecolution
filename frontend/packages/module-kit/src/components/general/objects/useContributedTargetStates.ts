import { useQueries } from '@tanstack/react-query'
import type { TargetRefDto } from '@green-ecolution/backend-client'
import { contributionsFor } from '../../../modules/objectContributions'
import { sortManifests } from '../../../modules/registry'
import { useActiveModules } from '../../../modules/useActiveModules'
import { useKeptStates } from './keptStates'
import { chunkIds, mergeStates, type ContributedStates } from './useContributedStates'

/** Requests of at most `OBJECT_IDS_MAX` ids per active task and object kind, merged by task, then target id. */
export function useContributedTargetStates(
  targets: readonly (TargetRefDto | null | undefined)[],
): ContributedStates {
  const { manifests } = useActiveModules()
  const activeKeys = new Set(manifests.map(({ key }) => key))
  const idsByKind = new Map<string, { module: string; kind: string; ids: string[] }>()
  for (const target of targets) {
    if (!target) continue
    const group = idsByKind.get(`${target.module}/${target.kind}`)
    if (group) group.ids.push(target.id)
    else idsByKind.set(`${target.module}/${target.kind}`, { ...target, ids: [target.id] })
  }

  const requests = [...idsByKind.values()].flatMap(({ ids, ...object }) =>
    contributionsFor(sortManifests(manifests), activeKeys, object).flatMap(
      ({ manifest, contribution }) =>
        chunkIds(ids).map((chunk) => ({
          task: manifest.key,
          query: contribution.statesByIds(chunk),
        })),
    ),
  )

  const current = useQueries({
    queries: requests.map(({ query }) => query),
    combine: (results) =>
      mergeStates(
        requests.map(({ task }, index) => ({
          task,
          data: results[index]?.data,
          pending: results[index]?.isPending ?? false,
        })),
      ),
  })
  return useKeptStates(current)
}
