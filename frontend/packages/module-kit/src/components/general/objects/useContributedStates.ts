import { useQueries } from '@tanstack/react-query'
import { useObjectContributions, type ObjectRef } from '../../../modules/objectContributions'

export type ContributedStates = Map<string, Record<string, unknown>>

/** One request per active task for the whole id list; none while the list is empty. */
export function useContributedStates(object: ObjectRef, ids: string[]): ContributedStates {
  const entries = useObjectContributions(object)
  return useQueries({
    queries: entries.map(({ contribution }) => ({
      ...contribution.statesByIds(ids),
      enabled: ids.length > 0,
    })),
    combine: (results) =>
      new Map(
        entries.flatMap(({ manifest }, index) => {
          const data = results[index]?.data
          return data ? [[manifest.key, data] as const] : []
        }),
      ),
  })
}
