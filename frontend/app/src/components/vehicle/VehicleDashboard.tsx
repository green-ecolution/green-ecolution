import { useTranslation } from 'react-i18next'
import { Badge, DetailedList } from '@green-ecolution/ui'
import { VehicleStatus } from '@green-ecolution/backend-client'
import EntityDetailHeader from '@green-ecolution/module-kit/components/general/EntityDetailHeader'
import GeneralLink from '@green-ecolution/module-kit/components/general/links/GeneralLink'
import EntityDetailActions from '@green-ecolution/module-kit/components/general/detail/EntityDetailActions'
import { vehicleApi, type Vehicle } from '@green-ecolution/module-kit/api/backendApi'
import { queryRoots } from '@green-ecolution/module-kit/api/queries'
import { useVehicleStatusDetails } from '@/hooks/details/useDetailsForVehicleStatus'
import { useVehicleTypeLabel } from '@/hooks/details/useDetailsForVehicleType'
import { shownCapacities, useCapacityKinds } from '@/modules/capacities'

interface VehicleDashboardProps {
  vehicle: Vehicle
}

const VehicleDashboard = ({ vehicle }: VehicleDashboardProps) => {
  const { t, i18n } = useTranslation(['vehicle', 'common'])
  const capacities = shownCapacities(useCapacityKinds(vehicle.organizationId), vehicle.capacities)
  const getVehicleStatusDetails = useVehicleStatusDetails()
  const getVehicleTypeLabel = useVehicleTypeLabel()
  const statusDetails = getVehicleStatusDetails(vehicle.status)
  const vehicleType = getVehicleTypeLabel(vehicle.type)
  const noData = t('common:state.noData')

  const vehicleData = [
    {
      label: t('detail.modelLabel'),
      value: vehicle?.model ?? noData,
    },
    {
      label: t('detail.typeLabel'),
      value: vehicleType ?? noData,
    },
    {
      label: t('detail.drivingLicenseLabel'),
      value: vehicle?.drivingLicense ?? noData,
    },
    {
      label: t('detail.heightLabel'),
      value: vehicle?.height ? t('detail.heightValue', { value: vehicle.height }) : noData,
    },
    {
      label: t('detail.widthLabel'),
      value: vehicle?.width ? t('detail.widthValue', { value: vehicle.width }) : noData,
    },
    {
      label: t('detail.numberPlateLabel'),
      value: vehicle?.numberPlate ?? noData,
    },
    ...capacities.map(({ capacity, amount }) => ({
      label: i18n.t(capacity.texts.vehicleField),
      value: t('detail.capacityValue', { value: amount, unit: i18n.t(capacity.texts.unit) }),
    })),
    {
      label: t('detail.lengthLabel'),
      value: vehicle?.length ? t('detail.lengthValue', { value: vehicle.length }) : noData,
    },
    {
      label: t('detail.weightLabel'),
      value: vehicle?.weight ? t('detail.weightValue', { value: vehicle.weight }) : noData,
    },
  ]

  return (
    <>
      <EntityDetailHeader
        backLink={{ link: { to: '/vehicles' }, label: t('detail.backLabel') }}
        title={<>{t('detail.title', { numberPlate: vehicle.numberPlate })}</>}
        badge={
          <Badge variant={statusDetails?.color ?? 'outline-dark'} size="lg">
            {statusDetails?.label ?? noData}
          </Badge>
        }
        actions={
          <EntityDetailActions
            edit={{
              link: { to: '/vehicles/$vehicleId/edit', params: { vehicleId: String(vehicle.id) } },
              label: t('detail.editLabel'),
              permission: 'vehicle:update',
            }}
            transfer={{
              permission: 'vehicle:update',
              organizationId: vehicle.organizationId,
              run: (organizationId) =>
                vehicleApi.transferVehicle({
                  vehicleId: vehicle.id,
                  transferRequest: { organizationId },
                }),
              invalidates: queryRoots.vehicle,
              texts: {
                dialogTitle: t('detail.transferDialogTitle', { numberPlate: vehicle.numberPlate }),
                dialogDescription: t('detail.transferDialogDescription'),
                success: t('detail.transferSuccessToast'),
                error: t('detail.transferErrorToast'),
              },
            }}
          />
        }
      >
        {vehicle.description && <p className="mb-4">{vehicle.description}</p>}
      </EntityDetailHeader>

      {vehicle.status == VehicleStatus.Active && (
        <div className="h-full shadow-cards flex flex-col gap-y-3 rounded-xl border border-green-light bg-green-light-50 p-6 mt-6">
          <div className="flex items-center justify-between">
            <p className="text-lg font-semibold">{t('detail.activeNotice')}</p>
            <GeneralLink
              label={t('detail.plansLinkLabel')}
              link={{
                to: '/plans',
              }}
            />
          </div>
        </div>
      )}

      <section className="mt-16">
        <DetailedList headline={t('detail.headline')} details={vehicleData} />
      </section>
    </>
  )
}

export default VehicleDashboard
