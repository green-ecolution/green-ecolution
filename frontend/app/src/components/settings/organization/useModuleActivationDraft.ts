import { useState } from 'react'
import { useQuery } from '@tanstack/react-query'
import type {
  ModuleKindDto,
  OrganizationModuleResponse,
  OrganizationModulesResponse,
} from '@green-ecolution/module-kit/api/backendApi'
import { organizationModulesQuery } from '@green-ecolution/module-kit/api/queries'
import { useUpdateOrganizationModules } from '@/hooks/useSettingsMutations'

type Flips = Record<string, boolean>

export interface ModuleActivationRow {
  key: string
  kind: ModuleKindDto
  buildsOn: string | null
  /** As drafted: the own switch, or on because a drafted active task builds on it. */
  enabled: boolean
  /** Only a tenant and the top organization switch; everything below follows. */
  switchable: boolean
  /** Drafted active tasks that keep this inventory on; while any does, its switch is fixed. */
  requiredBy: string[]
}

export interface ModuleActivationDraft {
  loading: boolean
  loadError: unknown
  dirty: boolean
  reset: () => void
  rows: ModuleActivationRow[]
  /** The switch as drafted, which a card's fields follow. */
  isEnabled: (key: string) => boolean
  setEnabled: (key: string, enabled: boolean) => void
  enabling: boolean
  disabling: boolean
  saveEnabling: () => Promise<void>
  saveDisabling: () => Promise<void>
}

const fingerprint = (orgId: string, response: OrganizationModulesResponse | undefined) =>
  response ? JSON.stringify([orgId, response]) : null

// Mirrors the server: a task's shown state is its own switch, an inventory is
// on by its own switch or because an active task builds on it.
const deriveRows = (modules: OrganizationModuleResponse[], flips: Flips): ModuleActivationRow[] => {
  const own = (module: OrganizationModuleResponse) => flips[module.key] ?? module.ownEnabled
  const activeTasks = modules.filter((module) => module.kind === 'task' && own(module))
  return modules.map((module) => {
    const requiredBy =
      module.kind === 'inventory'
        ? activeTasks.filter((task) => task.buildsOn === module.key).map((task) => task.key)
        : []
    return {
      key: module.key,
      kind: module.kind,
      buildsOn: module.buildsOn ?? null,
      enabled: own(module) || requiredBy.length > 0,
      switchable: module.switchable,
      requiredBy,
    }
  })
}

export const useModuleActivationDraft = (
  organizationId: string,
  { enabled }: { enabled: boolean },
): ModuleActivationDraft => {
  const { data: server, error } = useQuery({
    ...organizationModulesQuery(organizationId),
    enabled,
  })
  const updateModules = useUpdateOrganizationModules()
  // The edit remembers the response it was made on: a refetch that changed
  // nothing leaves a flip alone, one that moved a switch replaces it.
  const [edit, setEdit] = useState<{ key: string; flips: Flips } | null>(null)
  const serverKey = fingerprint(organizationId, server)
  const flips = edit?.key === serverKey ? edit.flips : {}
  const modules = enabled && server ? server.modules : []
  const rows = deriveRows(modules, flips)
  const rowOf = (key: string) => rows.find((row) => row.key === key)

  // Compared against the own value like the server does. An own switch-off of
  // a carried inventory is left out: the server refuses it while the task is on.
  const changes = (direction: boolean): Record<string, boolean> =>
    Object.fromEntries(
      modules
        .filter(
          (module) =>
            module.switchable &&
            flips[module.key] === direction &&
            module.ownEnabled !== direction &&
            (direction || rowOf(module.key)?.requiredBy.length === 0),
        )
        .map((module) => [module.key, direction]),
    )
  const enablingChanges = changes(true)
  const disablingChanges = changes(false)
  const enabling = Object.keys(enablingChanges).length > 0
  const disabling = Object.keys(disablingChanges).length > 0

  const send = async (modulesToWrite: Record<string, boolean>) => {
    if (Object.keys(modulesToWrite).length === 0) return
    await updateModules.mutateAsync({ orgId: organizationId, modules: modulesToWrite })
  }

  return {
    loading: !enabled || server === undefined,
    loadError: error,
    dirty: enabling || disabling,
    reset: () => setEdit(null),
    rows,
    isEnabled: (key) => rowOf(key)?.enabled ?? false,
    setEnabled: (key, value) => {
      const row = rowOf(key)
      if (!row || !row.switchable || row.requiredBy.length > 0 || serverKey === null) return
      setEdit({ key: serverKey, flips: { ...flips, [key]: value } })
    },
    enabling,
    disabling,
    saveEnabling: () => send(enablingChanges),
    saveDisabling: () => send(disablingChanges),
  }
}
