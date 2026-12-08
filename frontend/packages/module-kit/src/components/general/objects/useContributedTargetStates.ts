import { useQueries } from '@tanstack/react-query'
import type { TargetRefDto } from '@green-ecolution/backend-client'
import { contributionsFor } from '../../../modules/objectContributions'
import { sortManifests } from '../../../modules/registry'
import { useActiveModules } from '../../../modules/useActiveModules'
import type { ContributedStates } from './useContributedStates'

/** One request per active task and object kind for all given targets, keyed by task, then target id. */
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
    contributionsFor(sortManifests(manifests), activeKeys, object).map(
      ({ manifest, contribution }) => ({
        task: manifest.key,
        query: contribution.statesByIds(ids),
      }),
    ),
  )

  return useQueries({
    queries: requests.map(({ query }) => query),
    combine: (results) => {
      const states: ContributedStates = new Map()
      requests.forEach(({ task }, index) => {
        const data = results[index]?.data
        if (data) states.set(task, { ...states.get(task), ...data })
      })
      return states
    },
  })
}
