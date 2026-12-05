import FormForVehicle from '@/components/general/form/FormForVehicle'
import EntityFormPage from '@green-ecolution/module-kit/components/general/form/EntityFormPage'
import { VehicleForm } from '@/schema/vehicleSchema'
import { createFileRoute } from '@tanstack/react-router'
import {
  NEW_VEHICLE_DEFAULTS,
  useVehicleForm,
  vehicleCapacityDefaults,
} from '@/hooks/form/useVehicleForm'
import { useCapacityKinds } from '@/modules/capacities'
import { useTranslation } from 'react-i18next'

export const Route = createFileRoute('/_protected/vehicles/_formular/new/')({
  component: NewVehicle,
})

function NewVehicle() {
  const { t } = useTranslation('vehicle')
  const offered = useCapacityKinds(undefined)
  const { mutate, isError, error, form, navigationBlocker } = useVehicleForm('create', {
    initForm: { ...NEW_VEHICLE_DEFAULTS, capacities: vehicleCapacityDefaults(offered) },
    offered,
  })
  const onSubmit = (data: VehicleForm) => {
    mutate({ ...data })
  }

  return (
    <EntityFormPage
      backLink={{ link: { to: '/vehicles' }, label: t('create.backLabel') }}
      title={t('create.title')}
      description={t('create.description')}
      form={form}
      navigationBlocker={navigationBlocker}
    >
      <FormForVehicle
        onSubmit={onSubmit}
        displayError={isError}
        errorMessage={error?.message}
        capacities={offered}
      />
    </EntityFormPage>
  )
}
