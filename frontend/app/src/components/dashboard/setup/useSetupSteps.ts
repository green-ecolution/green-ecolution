import { useQuery } from '@tanstack/react-query'
import { dashboardQuery } from '@green-ecolution/module-kit/api/queries'
import { UNRESTRICTED } from '@green-ecolution/module-kit/lib/auth/permissions'
import { usePermissionsIn } from '@/lib/auth/usePermissionsIn'
import { useSettingsHomeOrganizationId } from '@/lib/auth/scope/settingsOrganization'
import { useActiveModules } from '@green-ecolution/module-kit/modules/useActiveModules'
import { setupSteps, type SetupStep } from './setupSteps'

/** `undefined` until the totals are known; a failed request must not read as "nothing set up". */
export function useSetupSteps(): SetupStep[] | undefined {
  const { manifests } = useActiveModules()
  const { data } = useQuery(dashboardQuery())
  const orgId = useSettingsHomeOrganizationId()
  const permissions = usePermissionsIn(orgId ?? null)
  if (!data || orgId === undefined) return undefined

  return setupSteps({
    orgId,
    activeModules: manifests.length,
    totals: data.totals,
    manifests,
    can: (permission) => permissions === UNRESTRICTED || permissions.has(permission),
  })
}
