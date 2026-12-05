import type { DefaultValues } from 'react-hook-form'
import { useTranslation } from 'react-i18next'
import {
  EntityFormConfig,
  useEntityForm,
} from '@green-ecolution/module-kit/hooks/form/useEntityForm'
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
