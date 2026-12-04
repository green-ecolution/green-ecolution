import { useQuery, type QueryClient } from '@tanstack/react-query'
import type { UserResponse } from '@green-ecolution/backend-client'
import { userQueries } from '@green-ecolution/module-kit/api/queries'
import { readAuthBypass } from '@green-ecolution/module-kit/lib/auth/runtimeConfig'
import {
  getOrganizationScope,
  useOrganizationScope,
} from '@green-ecolution/module-kit/lib/auth/scope/organizationScopeStore'

/** The root is the only organization without a parent. */
export const isRootMember = (me: UserResponse | undefined): boolean =>
  me?.organization != null && me.organization.parentId == null

/** Pages that concern the instance, not a tenant; every other route is operational. */
export const ADMIN_MODE_PATHS = ['/admin', '/settings', '/info', '/help', '/debug'] as const

export const isAdminModePath = (pathname: string): boolean =>
  ADMIN_MODE_PATHS.some((prefix) => pathname === prefix || pathname.startsWith(`${prefix}/`))

/**
 * Admin mode: a root member working without a scope sees the instance, not a
 * tenant. It needs a real login; the demo bypass has no home organization, so
 * the demo always shows the operational app.
 */
export function useAdminMode(): boolean {
  const bypass = readAuthBypass()
  const scope = useOrganizationScope()
  const { data: me } = useQuery({ ...userQueries.me(), enabled: !bypass })
  return !bypass && scope === null && isRootMember(me)
}

/** The route-guard twin of `useAdminMode`, for `beforeLoad`. */
export async function isAdminMode(queryClient: QueryClient): Promise<boolean> {
  if (readAuthBypass() || getOrganizationScope() !== null) return false
  const me = await queryClient.ensureQueryData(userQueries.me())
  return isRootMember(me)
}
