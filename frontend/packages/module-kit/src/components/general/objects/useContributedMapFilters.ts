import { useSearch } from '@tanstack/react-router'
import { listFilterValue } from '../../../lib/targets'
import { mapFilterParams } from '../../../modules/map'
import { useObjectContributions, type ObjectRef } from '../../../modules/objectContributions'

/**
 * The map filters of the active tasks, as parameters of the inventory's markers request.
 * Reads the current route's search, so only the map's own overview may call it.
 */
export function useContributedMapFilters(object: ObjectRef): Record<string, string[]> {
  const search: Record<string, unknown> = useSearch({ strict: false })
  const entries = useObjectContributions(object)
  return Object.fromEntries(
    entries.flatMap(({ manifest, contribution }) =>
      mapFilterParams(manifest.key, contribution).flatMap((param) => {
        const values = listFilterValue(search, param)
        return values.length > 0 ? [[param, values]] : []
      }),
    ),
  )
}
