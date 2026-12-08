import { useSearch } from '@tanstack/react-router'
import { z } from 'zod'

export const binsMapSearchSchema = z.object({
  bin: z.string().optional(),
})

export type BinsMapSearch = z.output<typeof binsMapSearchSchema>

/** The core `/map` route validated this key already but types it loosely; parse again to restore the type. */
export const useBinsMapSearch = (): BinsMapSearch =>
  useSearch({
    from: '/_protected/map',
    select: (search) => binsMapSearchSchema.parse(search),
    structuralSharing: true,
  })
