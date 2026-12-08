import { Suspense, useMemo, type ReactNode } from 'react'
import { useQuery } from '@tanstack/react-query'
import { useTranslation } from 'react-i18next'
import { TreeDeciduous } from 'lucide-react'
import type { SensorResponse } from '@green-ecolution/backend-client'
import MapPreview from '@green-ecolution/module-kit/components/map-gl/MapPreview'
import SensorMarker from '@green-ecolution/module-kit/components/map-gl/SensorMarker'
import useViewportBBox from '@green-ecolution/module-kit/components/map-gl/hooks/useViewportBBox'
import PlacementRow from '@green-ecolution/module-kit/components/sensor/detail/PlacementRow'
import ContributedMapLayers from '@green-ecolution/module-kit/components/general/objects/ContributedMapLayers'
import ContributedSensorLines from '@green-ecolution/module-kit/components/general/objects/ContributedSensorLines'
import { useContributedTargetStates } from '@green-ecolution/module-kit/components/general/objects/useContributedTargetStates'
import { useMediaQuery } from '@green-ecolution/module-kit/hooks/useMediaQuery'
import { formatBBox, treeQueries } from '../../api/queries'
import useTreeMarkerLayer, { type TreeMarkerPoint } from '../map-gl/layers/useTreeMarkerLayer'
import { isTreeTarget, treeObject, treeTarget } from '../../lib/targets'

const LOCATION_LAYER = 'gec-location-trees'

const LocationTreeLayer = () => {
  const bbox = useViewportBBox()
  const { data } = useQuery(treeQueries.markers({ bbox }))
  const trees = useMemo<TreeMarkerPoint[]>(
    () =>
      (data?.data ?? []).map((t) => ({
        id: t.id,
        longitude: t.longitude,
        latitude: t.latitude,
      })),
    [data],
  )
  useTreeMarkerLayer({
    trees,
    id: LOCATION_LAYER,
    interactive: false,
  })
  return (
    <ContributedMapLayers
      object={treeObject}
      bbox={formatBBox(bbox)}
      ids={trees.map(({ id }) => id)}
      beforeId={LOCATION_LAYER}
    />
  )
}

const TreeRow = ({ treeId }: { treeId: string }) => {
  const { t } = useTranslation('trees')
  const { data: tree, isLoading, isError } = useQuery(treeQueries.detail(treeId))
  const target = treeTarget(treeId)
  const states = useContributedTargetStates([target])

  if (isLoading) {
    return <div className="mx-3 my-2.5 h-11 rounded-lg bg-dark-50 animate-pulse" />
  }
  if (isError || !tree) {
    return (
      <PlacementRow
        icon={<TreeDeciduous />}
        caption={t('sensor.linkedTree.loadFailedTitle')}
        title={t('sensor.linkedTree.loadFailedDescription', { id: treeId })}
      />
    )
  }

  return (
    <PlacementRow
      icon={<TreeDeciduous />}
      caption={t('sensor.placement.treeLabel')}
      title={t('sensor.linkedTree.treeNumberLabel', { number: tree.number })}
      meta={
        <>
          <ContributedSensorLines target={target} states={states} />
          <span>{tree.species || t('sensor.linkedTree.unknownSpecies')}</span>
          <span>{t('sensor.linkedTree.plantedLabel', { year: tree.plantingYear })}</span>
        </>
      }
      link={{ to: '/trees/$treeId', params: { treeId: String(tree.id) } }}
    />
  )
}

const TreePlacement = ({ sensor, children }: { sensor: SensorResponse; children?: ReactNode }) => {
  const { t } = useTranslation('trees')
  const coord = sensor.location
  // On touch screens a pannable preview swallows the swipe meant to scroll the page.
  const mapInteractive = useMediaQuery('(pointer: fine)')
  const treeId = isTreeTarget(sensor.target) ? sensor.target.id : ''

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
            <LocationTreeLayer />
          </Suspense>
          <SensorMarker lng={coord.longitude} lat={coord.latitude} />
        </MapPreview>
      )}

      {children}

      <div className="divide-y divide-dark-100 overflow-hidden rounded-xl border border-dark-100">
        <TreeRow treeId={treeId} />
      </div>
    </>
  )
}

export default TreePlacement
