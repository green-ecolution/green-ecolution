import { useFormContext, useFormState, useWatch, type SubmitHandler } from 'react-hook-form'
import { useTranslation } from 'react-i18next'
import { FormField } from '@green-ecolution/ui'
import type { WasteBinForm } from '../lib/drafts'
import type { OrganizationResponse } from '@green-ecolution/backend-client'
import FormError from '@green-ecolution/module-kit/components/general/form/FormError'
import OrganizationField from '@green-ecolution/module-kit/components/general/form/OrganizationField'
import FormSubmitButton from '@green-ecolution/module-kit/components/general/form/FormSubmitButton'
import { parseDecimalInput } from '@green-ecolution/module-kit/lib/utils'
import PositionField from '@green-ecolution/module-kit/components/general/form/PositionField'
import type { LngLat } from '@green-ecolution/module-kit/components/map-gl/MapPlacement'

interface FormForWasteBinProps {
  onSubmit: SubmitHandler<WasteBinForm>
  displayError: boolean
  errorMessage?: string
  /** Selectable owning organizations; the field stays hidden below two. */
  organizations?: OrganizationResponse[]
  onBlur?: () => void
}

// The domain validator does not coerce, so a raw input string would reach the API.
// An empty field becomes undefined so it matches the form's defaults.
const asNumber = {
  setValueAs: (value: unknown) => (value === '' ? undefined : parseDecimalInput(value)),
} as const

const FormForWasteBin = ({
  onSubmit,
  displayError,
  errorMessage,
  organizations = [],
  onBlur,
}: FormForWasteBinProps) => {
  const { t } = useTranslation('waste')
  const { register, handleSubmit, control, setValue } = useFormContext<WasteBinForm>()
  const { errors } = useFormState({ control })
  const latitude = useWatch({ control, name: 'latitude' })
  const longitude = useWatch({ control, name: 'longitude' })

  const placeBin = ({ lat, lng }: LngLat) => {
    setValue('latitude', lat, { shouldValidate: true, shouldDirty: true })
    setValue('longitude', lng, { shouldValidate: true, shouldDirty: true })
  }

  const positionMissing = latitude == null || longitude == null
  const positionError = errors.latitude ?? errors.longitude
  const positionMessage = positionError
    ? positionMissing
      ? t('form.positionRequired')
      : positionError.message
    : undefined

  return (
    <form
      className="flex flex-col gap-y-6 lg:grid lg:grid-cols-2 lg:gap-x-11"
      onSubmit={handleSubmit(onSubmit)}
      onBlur={onBlur}
      // The domain validator owns every message; native bubbles would compete with it.
      noValidate
    >
      <div className="flex flex-col gap-y-6">
        <FormField
          label={t('form.numberLabel')}
          placeholder={t('form.numberPlaceholder')}
          required
          error={errors.number?.message}
          {...register('number')}
        />
        <FormField
          label={t('form.volumeLabel')}
          placeholder={t('form.volumePlaceholder')}
          type="number"
          required
          error={errors.volumeLiters?.message}
          {...register('volumeLiters', asNumber)}
        />
        <FormField
          label={t('form.depthLabel')}
          placeholder={t('form.depthPlaceholder')}
          type="number"
          step="1"
          required
          description={t('form.depthHint')}
          error={errors.depthCm?.message}
          {...register('depthCm', asNumber)}
        />
        <OrganizationField organizations={organizations} hint={t('form.organizationHint')} />
      </div>

      <PositionField
        lat={latitude}
        lng={longitude}
        onChange={placeBin}
        label={t('form.positionLabel')}
        hint={t('form.positionHint')}
        moveHint={t('form.positionMoveHint')}
        mapAriaLabel={t('form.mapAriaLabel')}
        error={positionMessage}
      />

      <FormError show={displayError} error={errorMessage} />
      <FormSubmitButton />
    </form>
  )
}

export default FormForWasteBin
