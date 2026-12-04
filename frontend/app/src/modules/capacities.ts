import { useSuspenseQuery } from '@tanstack/react-query'
import type { ModuleListResponse } from '@green-ecolution/backend-client'
import { modulesQuery } from '@green-ecolution/module-kit/api/queries'
import { useSettingsHomeOrganizationId } from '@/lib/auth/scope/settingsOrganization'
import {
  activeManifestsFrom,
  activeManifestsIn,
} from '@green-ecolution/module-kit/modules/activeModules'
import { moduleManifests } from '@green-ecolution/module-kit/modules/registry'
import type { ModuleCapacityKind, ModuleManifest } from '@green-ecolution/module-kit/modules/types'

/** A stored kind keeps its manifest's wording even where its module is switched off. */
export function capacityKindOf(
  kind: string,
  manifests: readonly ModuleManifest[] = moduleManifests,
): ModuleCapacityKind | undefined {
  return manifests.flatMap((m) => m.capacities ?? []).find((c) => c.kind === kind)
}

export function capacityOwnerOf(
  kind: string,
  manifests: readonly ModuleManifest[] = moduleManifests,
): ModuleManifest | undefined {
  return manifests.find((m) => m.capacities?.some((c) => c.kind === kind))
}

/** The stored amounts among `offered`, in the order the modules declare them. */
export function shownCapacities(
  offered: readonly ModuleCapacityKind[],
  stored: Record<string, number>,
): { capacity: ModuleCapacityKind; amount: number }[] {
  return offered.flatMap((capacity) =>
    stored[capacity.kind] === undefined ? [] : [{ capacity, amount: stored[capacity.kind] }],
  )
}

/** `organizationId` null: not yet known, so every reachable organization counts. */
export function capacityKindsIn(
  manifests: readonly ModuleManifest[],
  response: ModuleListResponse,
  organizationId: string | null,
): ModuleCapacityKind[] {
  const active = organizationId
    ? activeManifestsIn(manifests, response, organizationId)
    : activeManifestsFrom(manifests, response)
  return active.flatMap((m) => m.capacities ?? [])
}

/**
 * The kinds a vehicle or station of `organizationId` offers. Without one, the
 * organization a new object lands in: the scope, else the user's own.
 */
export function useCapacityKinds(organizationId: string | undefined): ModuleCapacityKind[] {
  const { data } = useSuspenseQuery(modulesQuery())
  const home = useSettingsHomeOrganizationId()
  return capacityKindsIn(moduleManifests, data, organizationId ?? home ?? null)
}
