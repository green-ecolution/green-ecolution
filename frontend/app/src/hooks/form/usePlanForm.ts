import { PLAN_FORM } from '@green-ecolution/module-kit/store/form/formDraftSlice'
import { queryRoots } from '@green-ecolution/module-kit/api/queries'
import type { PlanResponse } from '@green-ecolution/module-kit/api/backendApi'
import { planApi } from '@green-ecolution/module-kit/api/backendApi'
import { toPlanCreateRequest, toPlanFormUpdateRequest } from '@/lib/plans'
import { useIssueTranslator } from '@green-ecolution/module-kit/lib/i18n/validation'
import type { PlanningManifest } from '@green-ecolution/module-kit/modules/planning'
import { planDraftResolver, type PlanForm } from '@green-ecolution/module-kit/schema/planSchema'
import { DefaultValues } from 'react-hook-form'
import { useTranslation } from 'react-i18next'
import {
  EntityFormConfig,
  useEntityForm,
} from '@green-ecolution/module-kit/hooks/form/useEntityForm'

export const usePlanForm = (
  mutationType: 'create' | 'update',
  opts: {
    planId?: string
    initForm?: DefaultValues<PlanForm>
    planManifest?: PlanningManifest
  },
) => {
  const translate = useIssueTranslator()
  const { t } = useTranslation('plan')

  const planConfig: EntityFormConfig<PlanForm, PlanForm, PlanForm, PlanResponse> = {
    formType: PLAN_FORM,
    resolver: planDraftResolver<PlanForm>(translate),

    createFn: (body) => planApi.createPlan({ planCreateRequest: toPlanCreateRequest(body) }),
    updateFn: (id, body) =>
      planApi.updatePlan({ planId: id, planUpdateRequest: toPlanFormUpdateRequest(body) }),

    invalidates: queryRoots.plan,

    successRoute: (id) => ({
      to: '/plans/$planId',
      params: { planId: id.toString() },
    }),
    replaceOnSuccess: true,
    allowedPaths: [...(opts.planManifest?.planning.stopPickerPaths ?? [])],
    errorModule: opts.planManifest?.key,

    messages: {
      createLeave: t('form.createLeaveMessage'),
      updateLeave: t('form.updateLeaveMessage'),
      createSuccess: t('form.createSuccessMessage'),
      updateSuccess: t('form.updateSuccessMessage'),
    },
  }

  return useEntityForm<PlanForm, PlanForm, PlanForm, PlanResponse>(planConfig, mutationType, {
    entityId: opts.planId,
    initForm: opts.initForm,
  })
}
