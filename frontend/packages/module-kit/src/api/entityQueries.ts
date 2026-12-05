import { queryOptions } from '@tanstack/react-query'
import { isValidUuid } from './uuid'

// The API clamps per_page to 100, so a larger value would silently yield fewer rows per page.
const MAX_PAGE_SIZE = 100

export function listQuery<TParams, TPage>(
  key: readonly unknown[],
  fetch: (params?: TParams) => Promise<TPage>,
) {
  return (params?: TParams) =>
    queryOptions<TPage>({
      queryKey: [...key, params ?? {}],
      queryFn: () => fetch(params),
    })
}

export function detailQuery<T>(key: readonly unknown[], fetch: (id: string) => Promise<T>) {
  return (id: string) =>
    queryOptions<T>({
      queryKey: [...key, id],
      queryFn: () => fetch(id),
      enabled: isValidUuid(id),
    })
}

export async function fetchAllPages<T>(
  fetchPage: (
    page: number,
    perPage: number,
  ) => Promise<{ data: T[]; pagination: { totalPages: number } }>,
): Promise<T[]> {
  const first = await fetchPage(1, MAX_PAGE_SIZE)
  const rest = await Promise.all(
    Array.from({ length: Math.max(first.pagination.totalPages - 1, 0) }, (_, i) =>
      fetchPage(i + 2, MAX_PAGE_SIZE),
    ),
  )
  return [first, ...rest].flatMap((page) => page.data)
}

export function inIdOrder<T>(items: T[], ids: string[], idOf: (item: T) => string): T[] {
  const byId = new Map(items.map((item) => [idOf(item), item]))
  return ids.flatMap((id) => byId.get(id) ?? [])
}

export async function fetchByIds<T>(
  ids: string[],
  fetchChunk: (ids: string[]) => Promise<T[]>,
  idOf: (item: T) => string,
  chunk = 100,
): Promise<T[]> {
  const unique = [...new Set(ids)]
  const size = Math.max(1, chunk)
  const items: T[] = []
  for (let i = 0; i < unique.length; i += size) {
    items.push(...(await fetchChunk(unique.slice(i, i + size))))
  }
  return inIdOrder(items, ids, idOf)
}
