export const API_BASE = '/api-local'

/** Wire-shaped page: items are already snake_case, the generated client maps them. */
export const wirePage = <T>(
  items: T[],
  { totalUnfiltered }: { totalUnfiltered?: number } = {},
) => ({
  data: items,
  pagination: {
    current_page: 1,
    next_page: null,
    per_page: 25,
    prev_page: null,
    total_pages: 1,
    total_records: items.length,
    total_unfiltered: totalUnfiltered ?? items.length,
  },
})
