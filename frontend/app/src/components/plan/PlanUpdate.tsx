import { useSuspenseQuery } from '@tanstack/react-query'
import FormPageHeader from '@green-ecolution/module-kit/components/general/FormPageHeader'
import { useInitFormQuery } from '@green-ecolution/module-kit/hooks/form/useInitForm'
import { userQueries, vehicleQueries, planQueries } from '@green-ecolution/module-kit/api/queries'
import { format } from 'date-fns'
import { planDay } from '@green-ecolution/module-kit/lib/calendarDay'
import FormForPlan from '../general/form/FormForPlan'
import GeneralLink from '@green-ecolution/module-kit/components/general/links/GeneralLink'
import { showPlanStatusButton } from '@/hooks/details/useDetailsForPlanStatus'
import { Loading } from '@green-ecolution/ui'
import { Suspense } from 'react'
import { useTranslation } from 'react-i18next'
import DeleteSection from '../general/DeleteSection'
import { planApi, VehicleType } from '@green-ecolution/module-kit/api/backendApi'
import { planStatusQueryRoots } from '@green-ecolution/module-kit/lib/queryInvalidation'
import { planningManifests, planTextKey } from '@green-ecolution/module-kit/modules/planning'
import { useActiveModules } from '@green-ecolution/module-kit/modules/useActiveModules'
import { usePlanPermission } from '@/modules/usePlanPermission'
import { usePlanForm } from '@/hooks/form/usePlanForm'
import { PlanForm } from '@green-ecolution/module-kit/schema/planSchema'
import { FormProvider, SubmitHandler } from 'react-hook-form'
import { usePlanDraft } from '@green-ecolution/module-kit/store/form/useFormDraft'
import { useDateLocale } from '@green-ecolution/module-kit/lib/i18n/useFormatters'
import UnsavedChangesDialog from '@green-ecolution/module-kit/components/general/form/UnsavedChangesDialog'

interface PlanUpdateProps {
  planId: string
}

const PlanUpdate = ({ planId }: PlanUpdateProps) => {
  const { t, i18n } = useTranslation(['plan', 'common'])
  const dateLocale = useDateLocale()
  const draft = usePlanDraft<PlanForm>('update')
  const { initForm, loadedData } = useInitFormQuery(
    planQueries.detail(planId),
    (data) =>
      draft.data ?? {
        date: planDay(data.date),
        description: data.description,
        transporterId: data.transporter.id,
        trailerId: data.trailer?.id,
        transporterTankUsed: data.transporterCapacityUsed,
        // Every stop, also those the reader cannot see: the stop picker only
        // removes what the user removes, so a save keeps the hidden ones.
        stopIds: data.stops,
        module: data.module,
        status: data.status,
        driverIds: data.userIds,
        startPointName: data.startPointName ?? '',
      },
  )
  const { manifests } = useActiveModules()
  const planManifest = planningManifests(manifests).find(({ key }) => key === loadedData.module)
  const planning = planManifest?.planning
  const canUpdateStatus = usePlanPermission(planning, 'update')
  const canDelete = usePlanPermission(planning, 'delete')
  const { mutate, isError, error, form, navigationBlocker, saveDraft } = usePlanForm('update', {
    planId,
    initForm,
    planManifest,
  })

  const date = loadedData?.date
    ? format(planDay(loadedData.date), 'dd.MM.yyyy', { locale: dateLocale })
    : t('common:state.noData')

  const { data: users } = useSuspenseQuery(userQueries.list({ page: 1, perPage: 100 }))
  const { data: trailers } = useSuspenseQuery(vehicleQueries.list({ type: [VehicleType.Trailer] }))
  const { data: transporters } = useSuspenseQuery(
    vehicleQueries.list({ type: [VehicleType.Transporter] }),
  )

  const onSubmit: SubmitHandler<PlanForm> = (data) => mutate(data)

  const handleDeletePlan = () => {
    return planApi.deletePlan({ planId: planId })
  }

  return (
    <>
      <FormPageHeader
        backLink={{
          label: t('update.backLabel'),
          link: {
            to: `/plans/$planId`,
            params: { planId: planId?.toString() },
          },
        }}
        title={<>{t('update.title', { date })}</>}
      >
        <p>{i18n.t(planTextKey(planning, 'updateDescription', 'plan:update.description'))}</p>
        {canUpdateStatus && showPlanStatusButton(loadedData) && (
          <p className="mt-5 flex flex-wrap gap-x-4">
            {t('update.statusEditNotice')}
            <GeneralLink
              link={{
                to: `/plans/$planId/status/edit`,
                params: { planId: String(loadedData.id) },
              }}
              label={t('detail.updateStatusLabel')}
            />
          </p>
        )}
      </FormPageHeader>

      <section className="mt-10">
        <FormProvider {...form}>
          <FormForPlan
            displayError={isError}
            onSubmit={onSubmit}
            users={users.data}
            trailers={trailers.data}
            transporters={transporters.data}
            formType="update"
            planId={planId}
            organizationId={loadedData.organizationId}
            saveDraft={saveDraft}
            errorMessage={error?.message}
            onBlur={saveDraft}
          />
        </FormProvider>
      </section>

      {canDelete && (
        <Suspense
          fallback={<Loading className="mt-20 justify-center" label={t('update.deletingLabel')} />}
        >
          <DeleteSection
            mutationFn={handleDeletePlan}
            entityName={{ key: 'plan:entity.nameWithArticle' }}
            redirectUrl={{ to: '/plans' }}
            invalidates={planStatusQueryRoots(planning)}
          />
        </Suspense>
      )}

      <UnsavedChangesDialog blocker={navigationBlocker} />
    </>
  )
}

export default PlanUpdate
