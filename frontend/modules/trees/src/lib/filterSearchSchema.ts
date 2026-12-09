import { z } from 'zod'

/** The tree list's own filters; the filters tasks contribute arrive as `<task>.<name>` keys. */
export const filterSearchSchema = z.object({
  hasSensor: z.boolean().optional().catch(undefined),
  plantingYears: z.array(z.number()).optional().catch(undefined),
})

export type FilterSearch = z.infer<typeof filterSearchSchema>
