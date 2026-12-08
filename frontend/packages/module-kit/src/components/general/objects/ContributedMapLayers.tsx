import { Suspense, use, useEffect, useState } from 'react'
import type { Map as MaplibreMap } from 'maplibre-gl'
import { useObjectContributions, type ObjectRef } from '../../../modules/objectContributions'
import type { ContributedMapLayerProps } from '../../../modules/types'
import { MapContext } from '../../map-gl/MapContext'
import { isMapAlive } from '../../map-gl/mapReady'

interface ContributedMapLayersProps extends ContributedMapLayerProps {
  object: ObjectRef
}

// Effects run child first, so the inventory adds its layer after this component mounted.
function useLayerAdded(map: MaplibreMap | null, layerId: string | undefined): boolean {
  const [added, setAdded] = useState<string>()
  const onMap = (id: string) => (map && isMapAlive(map) ? Boolean(map.getLayer(id)) : false)
  const ready = !map || !layerId || added === layerId || onMap(layerId)

  useEffect(() => {
    if (ready || !map || !layerId) return
    const look = () => {
      if (isMapAlive(map) && map.getLayer(layerId)) setAdded(layerId)
    }
    map.on('styledata', look)
    map.on('sourcedata', look)
    return () => {
      map.off('styledata', look)
      map.off('sourcedata', look)
    }
  }, [ready, map, layerId])

  return ready
}

/** `beforeId` is the inventory's lowest layer; the task layers mount once it is on the map. */
const ContributedMapLayers = ({ object, bbox, ids, beforeId }: ContributedMapLayersProps) => {
  const entries = useObjectContributions(object)
  const ready = useLayerAdded(use(MapContext), beforeId)
  if (!ready) return null
  return entries.map(({ manifest, contribution: { MapLayer } }) =>
    MapLayer ? (
      <Suspense key={manifest.key} fallback={null}>
        <MapLayer bbox={bbox} ids={ids} beforeId={beforeId} />
      </Suspense>
    ) : null,
  )
}

export default ContributedMapLayers
