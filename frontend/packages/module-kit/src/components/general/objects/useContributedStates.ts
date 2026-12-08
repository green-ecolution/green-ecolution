import { useQueries } from '@tanstack/react-query'
import { useKeptStates } from './keptStates'
import { useObjectContributions, type ObjectRef } from '../../../modules/objectContributions'

/** Per task and object id; `loading` names the tasks with a pending request; see `isLoading` for one object. */
export type ContributedStates = Map<string, Record<string, unknown>> & {
  loading?: ReadonlySet<string>
}

/** True while the task's request is pending and has no state for this object yet. */
export function isLoading(states: ContributedStates | undefined, task: string, id: string) {
  return (states?.loading?.has(task) ?? false) && states?.get(task)?.[id] === undefined
}

/** The backend's `ObjectIdsBody::MAX`. */
export const OBJECT_IDS_MAX = 1000

export function chunkIds(ids: readonly string[]): string[][] {
  const chunks: string[][] = []
  for (let start = 0; start < ids.length; start += OBJECT_IDS_MAX)
    chunks.push(ids.slice(start, start + OBJECT_IDS_MAX))
  return chunks
}

export function mergeStates(
  requests: readonly {
    task: string
    data: Record<string, unknown> | undefined
    pending: boolean
  }[],
): ContributedStates {
  const states: ContributedStates = new Map()
  const loading = new Set<string>()
  for (const { task, data, pending } of requests) {
    if (pending) loading.add(task)
    if (data) states.set(task, { ...states.get(task), ...data })
  }
  states.loading = loading
  return states
}

/** Requests of at most `OBJECT_IDS_MAX` ids per active task; none while the list is empty. */
export function useContributedStates(object: ObjectRef, ids: string[]): ContributedStates {
  const entries = useObjectContributions(object)
  const requests = entries.flatMap(({ manifest, contribution }) =>
    chunkIds(ids).map((chunk) => ({ task: manifest.key, query: contribution.statesByIds(chunk) })),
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
