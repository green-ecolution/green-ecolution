import { useMemo } from 'react'
import { useQuery } from '@tanstack/react-query'
import TargetWizardStepFrame from '@green-ecolution/module-kit/components/sensor/TargetWizardStepFrame'
import LocationMapPreview from '@green-ecolution/module-kit/components/geolocation/LocationMapPreview'
import type { TargetWizardStepProps } from '@green-ecolution/module-kit/modules/types'
import { wasteBinQueries } from '../../../api/queries'
import { distanceMeters } from '@green-ecolution/module-kit/lib/geo'
import { isBinTarget } from '../../../lib/targets'
import BinPickList from '../BinPickList'
import { binSelection } from '../useBinSelection'

const SensorBinStep = ({
  current,
  onSelect,
  position,
  geolocationStatus: status,
  geolocationError: errorMessage,
  onRelocate,
}: TargetWizardStepProps) => {
  const { data, isLoading, isError, refetch } = useQuery(wasteBinQueries.markers())
  const selectedId = isBinTarget(current) ? current.id : null

  const bins = useMemo(() => {
    const all = data ?? []
    if (!position) return all
    const distance = (bin: (typeof all)[number]) => distanceMeters(position, bin)
    return all.slice().sort((a, b) => distance(a) - distance(b))
  }, [data, position])

  return (
    <TargetWizardStepFrame
      position={position}
      geolocationStatus={status}
      geolocationError={errorMessage}
      onRelocate={onRelocate}
      texts={{
        title: 'waste:sensor.wizard.bin.header.title',
        description: 'waste:sensor.wizard.bin.header.description',
        relocate: 'waste:sensor.wizard.bin.relocateButton',
        locating: 'waste:sensor.wizard.bin.locatingNotice',
      }}
    >
      {position && (
        <LocationMapPreview
          latitude={position.latitude}
          longitude={position.longitude}
          accuracyMeters={position.accuracy}
        />
      )}

      <div className="flex max-h-[28rem] flex-col">
        <BinPickList
          bins={bins}
          loading={isLoading}
          failed={isError}
          onRetry={() => void refetch()}
          selectedId={selectedId}
          onSelect={(bin) => onSelect(binSelection(bin))}
        />
      </div>
    </TargetWizardStepFrame>
  )
}

export default SensorBinStep
