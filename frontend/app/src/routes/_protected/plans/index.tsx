import { createFileRoute } from '@tanstack/react-router'
import { Plus } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { z } from 'zod'
import { PlanStatus } from '@green-ecolution/backend-client'
import { modulesQuery, userQueries, planQueries } from '@green-ecolution/module-kit/api/queries'
import ButtonLink from '@green-ecolution/module-kit/components/general/links/ButtonLink'
import ListPageHeader from '@green-ecolution/module-kit/components/general/ListPageHeader'
import PlanBoard from '@/components/plan/board/PlanBoard'
import { pendingLoading, prefetch } from '@green-ecolution/module-kit/lib/router'
import { activeManifestsFrom } from '@green-ecolution/module-kit/modules/activeModules'
import ModuleInactive from '@green-ecolution/module-kit/modules/ModuleInactive'
import { planModule, planTextKey } from '@green-ecolution/module-kit/modules/planning'
import { moduleManifests } from '@green-ecolution/module-kit/modules/registry'
import { useActiveModules } from '@green-ecolution/module-kit/modules/useActiveModules'
import { usePlanPermission } from '@/modules/usePlanPermission'

const boardSearchSchema = z.object({
  module: z.string().optional().catch(undefined),
})

export const Route = createFileRoute('/_protected/plans/')({
  component: Plans,
  validateSearch: boardSearchSchema,
  pendingComponent: pendingLoading({ key: 'plan:list.loadingLabel' }),
  loaderDeps: ({ search: { module } }) => ({ module }),
  loader: async ({ context: { queryClient }, deps }) => {
    const modules = await queryClient.ensureQueryData(modulesQuery())
    const planManifest = planModule(deps, activeManifestsFrom(moduleManifests, modules))
    if (!planManifest) return
    planManifest.planning.prefetch?.(queryClient)
    prefetch(
      queryClient,
      planQueries.boardColumn(planManifest.key, [PlanStatus.Planned]),
      'planQueries.boardColumn(planned)',
    )
    prefetch(
      queryClient,
      planQueries.boardColumn(planManifest.key, [PlanStatus.Active]),
      'planQueries.boardColumn(active)',
    )
    prefetch(queryClient, userQueries.list({ page: 1, perPage: 100 }), 'userQueries.list')
  },
})

function Plans() {
  const { t, i18n } = useTranslation('plan')
  const { module } = Route.useSearch()
  const { manifests } = useActiveModules()
  const planManifest = planModule({ module }, manifests)
  const canModify = usePlanPermission(planManifest?.planning, 'update')
  const canCreate = usePlanPermission(planManifest?.planning, 'create')

  if (!planManifest) return <ModuleInactive />

  return (
    <div className="mt-6">
      <div className="container">
        <ListPageHeader
          title={t('list.title')}
          description={i18n.t(
            canModify
              ? planTextKey(
                  planManifest.planning,
                  'listDescriptionCanModify',
                  'plan:list.descriptionCanModify',
                )
              : planTextKey(planManifest.planning, 'listDescription', 'plan:list.description'),
          )}
          action={
            canCreate && (
              <ButtonLink
                icon={Plus}
                label={t('list.createButton')}
                link={{ to: '/plans/new', search: { module: planManifest.key } }}
              />
            )
          }
        />
      </div>
      <section className="px-4 lg:px-10">
        <PlanBoard module={module} />
      </section>
    </div>
  )
}
