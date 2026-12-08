import { Suspense, type ReactNode } from 'react'
import { useQuery } from '@tanstack/react-query'
import { useTranslation } from 'react-i18next'
import { Trash2 } from 'lucide-react'
import type { SensorResponse } from '@green-ecolution/backend-client'
import MapPreview from '@green-ecolution/module-kit/components/map-gl/MapPreview'
import SensorMarker from '@green-ecolution/module-kit/components/map-gl/SensorMarker'
import PlacementRow from '@green-ecolution/module-kit/components/sensor/detail/PlacementRow'
import ContributedSensorLines from '@green-ecolution/module-kit/components/general/objects/ContributedSensorLines'
import { useContributedTargetStates } from '@green-ecolution/module-kit/components/general/objects/useContributedTargetStates'
import { useMediaQuery } from '@green-ecolution/module-kit/hooks/useMediaQuery'
import { binQueries } from '../../api/queries'
import { binTarget, isBinTarget } from '../../lib/targets'

const BinRow = ({ binId }: { binId: string }) => {
  const { t } = useTranslation('bins')
  const { data: bin, isLoading, isError } = useQuery(binQueries.detail(binId))
  const target = binTarget(binId)
  const states = useContributedTargetStates([target])

  if (isLoading) {
    return <div className="mx-3 my-2.5 h-11 animate-pulse rounded-lg bg-dark-50" />
  }
  if (isError || !bin) {
    return (
      <PlacementRow
        icon={<Trash2 />}
        caption={t('sensor.linkedBin.loadFailedTitle')}
        title={t('sensor.linkedBin.loadFailedDescription', { id: binId })}
      />
    )
  }

  return (
    <PlacementRow
      icon={<Trash2 />}
      caption={t('sensor.placement.binLabel')}
      title={bin.number}
      meta={
        <>
          <ContributedSensorLines target={target} states={states} />
          <span>{t('units.liters', { value: bin.volumeLiters })}</span>
        </>
      }
      link={{ to: '/bins/$binId', params: { binId: bin.id } }}
    />
  )
}

const BinPlacement = ({ sensor, children }: { sensor: SensorResponse; children?: ReactNode }) => {
  const { t } = useTranslation('bins')
  const coord = sensor.location
  // On touch screens a pannable preview swallows the swipe meant to scroll the page.
  const mapInteractive = useMediaQuery('(pointer: fine)')
  const binId = isBinTarget(sensor.target) ? sensor.target.id : ''

  return (
    <>
      {coord && (
        <MapPreview
          center={[coord.longitude, coord.latitude]}
          zoom={17}
          interactive={mapInteractive}
          ariaLabel={t('sensor.placement.mapAriaLabel')}
          className="h-48 sm:h-56 xl:h-52"
        >
          <Suspense fallback={null}>
            <SensorMarker lng={coord.longitude} lat={coord.latitude} />
          </Suspense>
        </MapPreview>
      )}

      {children}

      <div className="divide-y divide-dark-100 overflow-hidden rounded-xl border border-dark-100">
        <BinRow binId={binId} />
      </div>
    </>
  )
}

export default BinPlacement
