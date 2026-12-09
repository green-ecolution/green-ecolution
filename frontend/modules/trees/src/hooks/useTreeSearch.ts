import type { TreeResponse } from '@green-ecolution/backend-client'
import { keepPreviousData, useInfiniteQuery } from '@tanstack/react-query'
import { treeQueries } from '../api/queries'

export const useTreeSearch = (q: string, showAll = false) => {
  const trimmed = q.trim()
  const enabled = showAll || trimmed.length > 0

  const query = useInfiniteQuery({
    ...treeQueries.search(trimmed),
    enabled,
    placeholderData: keepPreviousData,
    // Avoid a full multi-page refetch when the query is re-enabled (toggling
    // "show all"); that refetch races with fetchNextPage and stalls paging.
    staleTime: 5 * 60 * 1000,
  })

  const items: TreeResponse[] = query.data?.pages.flatMap((p) => p.data ?? []) ?? []
  const total =
    query.data?.pages[query.data.pages.length - 1]?.pagination?.totalRecords ?? items.length

  return { ...query, enabled, trimmed, items, total }
}
