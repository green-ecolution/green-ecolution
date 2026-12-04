import { useQueries } from '@tanstack/react-query'
import type { PlanInListResponse } from '@green-ecolution/backend-client'
import { planQueries } from '@green-ecolution/module-kit/api/queries'
import { satisfies } from '@green-ecolution/module-kit/lib/auth/permissions'
import { usePermissions } from '@green-ecolution/module-kit/lib/auth/usePermissions'
import {
  planningManifests,
  type PlanningManifest,
} from '@green-ecolution/module-kit/modules/planning'
import { useActiveModules } from '@green-ecolution/module-kit/modules/useActiveModules'
import { useNow } from './useNow'

export interface TodayPlan {
  plan: PlanInListResponse
  manifest: PlanningManifest
}

export interface TodayPlans {
  /** Planning modules whose plans the user may read; without one there is no day overview. */
  modules: PlanningManifest[]
  plans: TodayPlan[]
  isPending: boolean
  /** Some module's plans failed to load; `plans` then lacks them and must not count as all of today. */
  isError: boolean
}

/** Today's plans of every readable planning module; the figure and the list share these queries. */
export function useTodayPlans(): TodayPlans {
  const { manifests } = useActiveModules()
  const permissions = usePermissions()
  const modules = planningManifests(manifests).filter(({ planning }) =>
    satisfies(permissions, [`${planning.planResource}:read`]),
  )
  const today = useNow()
  const results = useQueries({
    queries: modules.map(({ key }) => planQueries.listForDate(key, today)),
  })

  return {
    modules,
    plans: results.flatMap(({ data }, index) =>
      (data?.data ?? []).map((plan) => ({ plan, manifest: modules[index] })),
    ),
    isPending: results.some(({ isPending }) => isPending),
    isError: results.some(({ isError }) => isError),
  }
}
