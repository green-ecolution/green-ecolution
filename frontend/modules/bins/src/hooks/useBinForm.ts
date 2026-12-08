import type { DefaultValues } from 'react-hook-form'
import { useTranslation } from 'react-i18next'
import {
  EntityFormConfig,
  useEntityForm,
} from '@green-ecolution/module-kit/hooks/form/useEntityForm'
import { useIssueTranslator } from '@green-ecolution/module-kit/lib/i18n/validation'
import { binApi, type Bin, type BinCreate, type BinUpdate } from '../api/client'
import { binRoots } from '../api/roots'
import { binDraftResolver, type BinForm } from '../lib/drafts'
import { BINS } from '../lib/targets'

export const BIN_FORM = 'bin'

// Every field the form registers needs a key, the empty numbers included: a
// registered field missing here marks the untouched form as dirty.
export const NEW_BIN_DEFAULTS: DefaultValues<BinForm> = {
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
}: BinForm): BinCreate => ({
  number,
  latitude,
  longitude,
  volumeLiters,
  depthCm,
  organizationId,
})

// The owner changes only through a transfer, never through an edit.
const toUpdate = ({ number, latitude, longitude, volumeLiters, depthCm }: BinForm): BinUpdate => ({
  number,
  latitude,
  longitude,
  volumeLiters,
  depthCm,
})

export const useBinForm = (
  mutationType: 'create' | 'update',
  opts: {
    binId?: string
    initForm?: DefaultValues<BinForm>
    disableNavigationBlock?: boolean
  },
) => {
  const translate = useIssueTranslator(BINS)
  const { t } = useTranslation('bins')

  const config: EntityFormConfig<BinForm, BinForm, BinForm, Bin> = {
    formType: BIN_FORM,
    resolver: binDraftResolver<BinForm>(translate),

    createFn: (body) => binApi.createBin({ binCreateRequest: toCreate(body) }),
    updateFn: (id, body) => binApi.updateBin({ binId: id, binUpdateRequest: toUpdate(body) }),

    invalidates: binRoots.bin,

    successRoute: (id) => ({ to: '/bins/$binId', params: { binId: id } }),
    replaceOnSuccess: true,
    allowedPaths: [],
    errorModule: BINS,

    messages: {
      createLeave: t('form.createLeaveMessage'),
      updateLeave: t('form.updateLeaveMessage'),
      createSuccess: t('form.createSuccessMessage'),
      updateSuccess: t('form.updateSuccessMessage'),
    },
  }

  return useEntityForm<BinForm, BinForm, BinForm, Bin>(config, mutationType, {
    entityId: opts.binId,
    initForm: opts.initForm,
    disableNavigationBlock: opts.disableNavigationBlock,
  })
}
