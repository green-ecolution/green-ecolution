import { useSearch } from '@tanstack/react-router'
import { z } from 'zod'

export const treesMapSearchSchema = z.object({
  tree: z.string().optional(),
})

export type TreesMapSearch = z.output<typeof treesMapSearchSchema>

/** The core `/map` route validated this key already but types it loosely; parse again to restore the type. */
export const useTreesMapSearch = (): TreesMapSearch =>
  useSearch({
    from: '/_protected/map',
    select: (search) => treesMapSearchSchema.parse(search),
    structuralSharing: true,
  })
