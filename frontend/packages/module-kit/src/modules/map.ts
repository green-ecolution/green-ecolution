import { z } from 'zod'
import { MAP_ZOOM_SCALE_MAX, MAP_ZOOM_SCALE_MIN } from '../lib/mapConfig'
import type { ModuleManifest, ObjectContribution } from './types'

export const coreMapSearchSchema = z.object({
  selected: z.string().optional(),
  // No default: the absence of a deep link is what lets the organization's own
  // centre decide where the map opens. A hardcoded fallback here would win over
  // it on every plain /map visit.
  lat: z.number().optional().catch(undefined),
  lng: z.number().optional().catch(undefined),
  sensorId: z.string().optional(),
  // Checked against the scale, not against a working range: how far this
  // organization lets its map zoom is a setting, and MapLibre clamps to it.
  zoom: z
    .number()
    .int()
    .min(MAP_ZOOM_SCALE_MIN)
    .max(MAP_ZOOM_SCALE_MAX)
    .optional()
    .catch(undefined),
})

/** Module keys stay loose here; each module reads its own keys through its own schema. */
export type MapSearch = z.output<typeof coreMapSearchSchema> & Record<string, unknown>

const contributedMapFilter = z.array(z.string()).optional().catch(undefined)

/** The search keys `<task>.<name>` a task's map UI writes for one of its contributions. */
export function mapFilterParams(task: string, contribution: ObjectContribution): string[] {
  return (contribution.mapFilters ?? []).map((name) => `${task}.${name}`)
}

export function mapSearchSchemaFor(manifests: readonly ModuleManifest[]): z.ZodObject {
  return manifests.reduce<z.ZodObject>((schema, { key, map, objectContributions }) => {
    const withMap = map ? schema.extend(map.searchSchema.shape) : schema
    // Declared, not loose: the dotted keys must survive validation, unknown ones must not.
    const contributed = (objectContributions ?? []).flatMap((contribution) =>
      mapFilterParams(key, contribution).map((param) => [param, contributedMapFilter] as const),
    )
    return contributed.length > 0 ? withMap.extend(Object.fromEntries(contributed)) : withMap
  }, coreMapSearchSchema)
}

export function interactiveLayerIdsFor(manifests: readonly ModuleManifest[]): string[] {
  return manifests.flatMap(({ map }) => map?.interactiveLayerIds ?? [])
}
