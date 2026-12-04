import { useQuery } from '@tanstack/react-query'
import { dashboardQuery } from '@/api/queries'
import { UNRESTRICTED } from '@/lib/auth/permissions'
import { usePermissionsIn } from '@/lib/auth/usePermissionsIn'
import { useSettingsHomeOrganizationId } from '@/lib/auth/scope/settingsOrganization'
import { useActiveModules } from '@/modules/useActiveModules'
import { setupSteps, type SetupStep } from './setupSteps'

/** `undefined` until the totals are known; a failed request must not read as "nothing set up". */
export function useSetupSteps(): SetupStep[] | undefined {
  const { manifests } = useActiveModules()
  const { data } = useQuery(dashboardQuery())
  const orgId = useSettingsHomeOrganizationId()
  const permissions = usePermissionsIn(orgId ?? null)
  if (!data || orgId === undefined) return undefined

  const totals = new Map(data.totals.map(({ kind, count }) => [kind, count]))
  return setupSteps({
    orgId,
    activeModules: manifests.length,
    totals,
    manifests,
    can: (permission) => permissions === UNRESTRICTED || permissions.has(permission),
  })
}
