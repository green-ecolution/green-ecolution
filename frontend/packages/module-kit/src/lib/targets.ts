import type { TargetRefDto } from '@green-ecolution/backend-client'
import type {
  I18nKey,
  ModuleManifest,
  ModuleSensorListFilter,
  ModuleTarget,
  ModuleTargetTexts,
} from '../modules/types'

export interface SensorTargetKind {
  module: string
  target: ModuleTarget
}

export interface SensorListFilterEntry {
  module: string
  kind: string
  filter: ModuleSensorListFilter
}

export function sensorTargetKinds(manifests: readonly ModuleManifest[]): SensorTargetKind[] {
  return manifests.flatMap(({ key, targets }) =>
    (targets ?? []).map((target) => ({ module: key, target })),
  )
}

/** The kind a new link goes to when only one is on offer; with several the user picks one later. */
export function soleTargetKind(manifests: readonly ModuleManifest[]): ModuleTarget | undefined {
  const kinds = sensorTargetKinds(manifests)
  return kinds.length === 1 ? kinds[0].target : undefined
}

export function targetTextKey(
  target: ModuleTarget | undefined,
  text: keyof ModuleTargetTexts,
  coreKey: I18nKey,
): I18nKey {
  return target?.texts?.[text] ?? coreKey
}

/** Undefined for a target whose module is unknown or not among the given manifests. */
export function targetDescriptor(
  manifests: readonly ModuleManifest[],
  ref: TargetRefDto | null | undefined,
): ModuleTarget | undefined {
  if (!ref) return undefined
  return sensorTargetKinds(manifests).find(
    ({ module, target }) => module === ref.module && target.kind === ref.kind,
  )?.target
}

/** Filters of the given manifests only, so callers pass the active ones to leave an inactive task out. */
export function sensorListFiltersOf(manifests: readonly ModuleManifest[]): SensorListFilterEntry[] {
  const ofTargets = sensorTargetKinds(manifests).flatMap(({ module, target }) =>
    target.listFilter ? [{ module, kind: target.kind, filter: target.listFilter }] : [],
  )
  const declares = (inventory: string, kind: string) =>
    manifests.some(
      (manifest) =>
        manifest.key === inventory &&
        manifest.kind.type === 'inventory' &&
        (manifest.objects ?? []).some((object) => object.kind === kind),
    )
  const ofContributions = manifests.flatMap(({ key, kind: moduleKind, objectContributions }) => {
    if (moduleKind.type !== 'task' || !moduleKind.buildsOn) return []
    const { buildsOn } = moduleKind
    return (objectContributions ?? []).flatMap(({ kind, sensorListFilter }) =>
      sensorListFilter && declares(buildsOn, kind)
        ? [{ module: key, kind, filter: sensorListFilter }]
        : [],
    )
  })
  return [...ofTargets, ...ofContributions]
}

/** A module's search param is untyped in the core schema; anything but a string list reads as unset. */
export function listFilterValue(search: Record<string, unknown>, param: string): string[] {
  const value = search[param]
  return Array.isArray(value)
    ? value.filter((entry): entry is string => typeof entry === 'string')
    : []
}
