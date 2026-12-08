import { useSearch } from '@tanstack/react-router'
import { z } from 'zod'
import { WateringStatus } from '@green-ecolution/backend-client'

/**
 * The map filter irrigation contributes to the trees (`<task>.<mapFilter>`); the trees forward
 * it to their markers request, the cluster layers filter by it on the client.
 */
export const WATERING_STATUS_PARAM = 'irrigation.watering_status'

export const irrigationMapSearchSchema = z.object({
  [WATERING_STATUS_PARAM]: z.array(z.enum(WateringStatus)).optional().catch(undefined),
  cluster: z.string().optional(),
  clusterId: z.string().optional(),
  q: z.string().optional().catch(undefined),
})

export type IrrigationMapSearch = z.output<typeof irrigationMapSearchSchema>

/**
 * The core `/map` route already validated these keys with this schema (the
 * manifest's `map.searchSchema`) but types them loosely; parsing again
 * restores the type, and structural sharing keeps unchanged values stable.
 */
export const useIrrigationMapSearch = (): IrrigationMapSearch =>
  useSearch({
    from: '/_protected/map',
    select: (search) => irrigationMapSearchSchema.parse(search),
    structuralSharing: true,
  })

/** Parses instead of trusting the caller: a non-strict search arrives widened. */
export const wateringStatusesOf = (search: unknown): WateringStatus[] =>
  irrigationMapSearchSchema.parse(search)[WATERING_STATUS_PARAM] ?? []
