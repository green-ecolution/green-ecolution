import { z } from 'zod'
import { WateringStatus } from '@green-ecolution/backend-client'

export const filterSearchSchema = z.object({
  wateringStatuses: z.array(z.enum(WateringStatus)).optional().catch(undefined),
  regions: z.array(z.string()).optional().catch(undefined),
})

export type FilterSearch = z.infer<typeof filterSearchSchema>
