import type { Action } from '@green-ecolution/module-kit/lib/auth/permissions'
import { useHasPermission } from '@green-ecolution/module-kit/lib/auth/useHasPermission'
import type { ModulePlanning } from '@green-ecolution/module-kit/modules/types'

/** False without a planning module: an empty requirement would let everyone through. */
export function usePlanPermission(planning: ModulePlanning | undefined, action: Action): boolean {
  const allowed = useHasPermission(planning ? [`${planning.planResource}:${action}`] : [])
  return !!planning && allowed
}
