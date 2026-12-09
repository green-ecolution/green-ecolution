import { describe, expect, it, vi } from 'vitest'
import { QueryClient, type QueryKey } from '@tanstack/react-query'
import { invalidateRoots } from '@green-ecolution/module-kit/lib/queryInvalidation'
import { treeQueries } from './queries'
import { treesRoots } from './roots'

const TREE_ID = '0190a8e9-7c4f-7000-8000-000000000002'

describe('treesRoots', () => {
  it('reaches every key root a tree query can live under', async () => {
    const queryClient = new QueryClient({
      defaultOptions: { queries: { staleTime: 60_000, retry: false } },
    })
    const keys: QueryKey[] = [
      treeQueries.detail(TREE_ID).queryKey,
      treeQueries.list().queryKey,
      treeQueries.plantingYears().queryKey,
      treeQueries.nearest({ lat: 54.78, lng: 9.44 }).queryKey,
      treeQueries.markers({ bbox: { swLat: 54.7, swLng: 9.4, neLat: 54.8, neLng: 9.5 } }).queryKey,
      treeQueries.search('Eiche').queryKey,
    ]
    keys.forEach((key) => queryClient.setQueryData(key, { seeded: true }))

    await invalidateRoots(
      queryClient,
      { invalidate: vi.fn().mockResolvedValue(undefined) },
      treesRoots.tree,
    )

    keys.forEach((key) => expect(queryClient.getQueryState(key)?.isInvalidated).toBe(true))
  })
})
