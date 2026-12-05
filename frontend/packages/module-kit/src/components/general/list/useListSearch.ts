import { useCallback } from 'react'

type SearchUpdater = (prev: Record<string, unknown>) => Record<string, unknown>

type NavigateFn = (options: { search: SearchUpdater; replace?: boolean }) => Promise<void>

/** What `getRouteApi(id)` returns; callers keep `getRouteApi` so the route module does not import itself. */
interface ListRoute<TSearch> {
  useSearch: () => TSearch
  useNavigate: () => unknown
}

export function useListSearch<TSearch extends { page: number; q?: string }>(
  route: ListRoute<TSearch>,
) {
  const search = route.useSearch()
  const navigate = route.useNavigate() as NavigateFn

  // Every change resets `page`: a narrower filter can leave the current page empty.
  const patch = useCallback(
    (next: Partial<TSearch>, replace = false) => {
      navigate({ search: (prev) => ({ ...prev, ...next, page: 1 }), replace }).catch((err) =>
        console.error('Navigation failed:', err),
      )
    },
    [navigate],
  )

  const setQuery = useCallback(
    (q: string) => patch({ q: q.length > 0 ? q : undefined } as Partial<TSearch>, true),
    [patch],
  )

  const setValues = useCallback(
    (key: keyof TSearch, values: string[] | undefined) =>
      patch({ [key]: values && values.length > 0 ? values : undefined } as Partial<TSearch>),
    [patch],
  )

  return { search, patch, setQuery, setValues }
}
