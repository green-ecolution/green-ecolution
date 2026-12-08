import { useQueries, useQuery } from '@tanstack/react-query'
import { clusterQueries } from '../api/queries'

/** The clusters to pick from, and the name of any selected one, also beyond the first page. */
export const useClusterOptions = (selectedIds: string[]) => {
  const { data: clusterPage } = useQuery(clusterQueries.list({ perPage: 100 }))
  const options = (clusterPage?.data ?? []).map((cluster) => ({
    value: String(cluster.id),
    label: cluster.name,
  }))
  // A cluster selected via a shared link can sit outside the first 100
  // clusters (backend's Pagination::MAX_PER_PAGE), so its name never reaches
  // the options; resolve it individually rather than showing the raw id.
  const missingIds = selectedIds.filter((id) => !options.some((option) => option.value === id))
  const missing = useQueries({ queries: missingIds.map((id) => clusterQueries.detail(id)) })
  const missingNames = new Map(
    missingIds
      .map((id, index) => [id, missing[index]?.data?.name] as const)
      .filter((entry): entry is [string, string] => entry[1] !== undefined),
  )
  const labelOf = (id: string) =>
    options.find((option) => option.value === id)?.label ?? missingNames.get(id)
  return { options, labelOf }
}
