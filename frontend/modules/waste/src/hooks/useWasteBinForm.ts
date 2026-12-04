import { useEffect, useMemo } from 'react'
import { useQuery } from '@tanstack/react-query'
import { useWatch, type DefaultValues, type UseFormReturn } from 'react-hook-form'
import { useTranslation } from 'react-i18next'
import type { OrganizationResponse } from '@green-ecolution/backend-client'
import { organizationQueries } from '@green-ecolution/module-kit/api/queries'
import {
  EntityFormConfig,
  useEntityForm,
} from '@green-ecolution/module-kit/hooks/form/useEntityForm'
import {
  byOrgName,
  orgsWithPermission,
} from '@green-ecolution/module-kit/lib/auth/organizationScope'
import { readAuthBypass } from '@green-ecolution/module-kit/lib/auth/runtimeConfig'
import { useHasPermission } from '@green-ecolution/module-kit/lib/auth/useHasPermission'
import {
  useEffectiveRoles,
  useHomeOrganizationId,
} from '@green-ecolution/module-kit/lib/auth/scope/effectiveRoles'
import { useIssueTranslator } from '@green-ecolution/module-kit/lib/i18n/validation'
import { wasteBinApi, type WasteBin, type WasteBinCreate, type WasteBinUpdate } from '../api/client'
import { wasteRoots } from '../api/roots'
import { wasteBinDraftResolver, type WasteBinForm } from '../lib/drafts'
import { WASTE } from '../lib/targets'

export const WASTE_BIN_FORM = 'waste-bin'

// Every field the form registers needs a key, the empty numbers included: a
// registered field missing here marks the untouched form as dirty.
export const NEW_WASTE_BIN_DEFAULTS: DefaultValues<WasteBinForm> = {
  number: '',
  volumeLiters: undefined,
  depthCm: undefined,
}

const toCreate = ({
  number,
  latitude,
  longitude,
  volumeLiters,
  depthCm,
  organizationId,
}: WasteBinForm): WasteBinCreate => ({
  number,
  latitude,
  longitude,
  volumeLiters,
  depthCm,
  organizationId,
})

// The owner changes only through a transfer, never through an edit.
const toUpdate = ({
  number,
  latitude,
  longitude,
  volumeLiters,
  depthCm,
}: WasteBinForm): WasteBinUpdate => ({ number, latitude, longitude, volumeLiters, depthCm })

export const useWasteBinForm = (
  mutationType: 'create' | 'update',
  opts: {
    wasteBinId?: string
    initForm?: DefaultValues<WasteBinForm>
    disableNavigationBlock?: boolean
  },
) => {
  const translate = useIssueTranslator(WASTE)
  const { t } = useTranslation('waste')

  const config: EntityFormConfig<WasteBinForm, WasteBinForm, WasteBinForm, WasteBin> = {
    formType: WASTE_BIN_FORM,
    resolver: wasteBinDraftResolver<WasteBinForm>(translate),

    createFn: (body) => wasteBinApi.createWasteBin({ wasteBinCreateRequest: toCreate(body) }),
    updateFn: (id, body) =>
      wasteBinApi.updateWasteBin({ wasteBinId: id, wasteBinUpdateRequest: toUpdate(body) }),

    invalidates: wasteRoots.bin,

    successRoute: (id) => ({ to: '/waste-bins/$wasteBinId', params: { wasteBinId: id } }),
    replaceOnSuccess: true,
    allowedPaths: [],
    errorModule: WASTE,

    messages: {
      createLeave: t('form.createLeaveMessage'),
      updateLeave: t('form.updateLeaveMessage'),
      createSuccess: t('form.createSuccessMessage'),
      updateSuccess: t('form.updateSuccessMessage'),
    },
  }

  return useEntityForm<WasteBinForm, WasteBinForm, WasteBinForm, WasteBin>(config, mutationType, {
    entityId: opts.wasteBinId,
    initForm: opts.initForm,
    disableNavigationBlock: opts.disableNavigationBlock,
  })
}

/**
 * Organizations a new bin may be created in, with the own one preselected.
 *
 * The list needs `organization:read`; without it nothing is selected and no
 * `organizationId` is sent, so the backend falls back to the caller's own.
 */
export function useWasteBinOrganizations(
  form: UseFormReturn<WasteBinForm>,
): OrganizationResponse[] {
  const bypass = readAuthBypass()
  const canReadOrganizations = useHasPermission(['organization:read'])
  const roles = useEffectiveRoles()
  const homeOrganizationId = useHomeOrganizationId()
  const { data: orgs } = useQuery({
    ...organizationQueries.list(),
    enabled: canReadOrganizations,
  })

  const organizations = useMemo(() => {
    if (!orgs) return []
    // Bypass mirrors the backend's unrestricted mode: every visible org counts.
    if (bypass) return [...orgs].sort(byOrgName)
    return orgsWithPermission(orgs, roles ?? [], 'waste_bin:create')
  }, [orgs, roles, bypass])

  const organizationId = useWatch({ control: form.control, name: 'organizationId' })

  useEffect(() => {
    if (organizationId || organizations.length === 0) return
    const own = organizations.find((org) => org.id === homeOrganizationId)
    // A preselection is a default, not an edit. resetField only acts on a registered
    // field, and the picker is not rendered while there is a single organization.
    form.register('organizationId')
    form.resetField('organizationId', { defaultValue: (own ?? organizations[0]).id })
  }, [organizationId, organizations, homeOrganizationId, form])

  return organizations
}
