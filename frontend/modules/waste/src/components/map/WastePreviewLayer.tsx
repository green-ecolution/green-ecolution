import { useEffect } from 'react'
import { useSuspenseQuery } from '@tanstack/react-query'
import type { GeoJSONSource } from 'maplibre-gl'
import { useMaplibreMap } from '@green-ecolution/module-kit/components/map-gl/MapContext'
import { isMapAlive } from '@green-ecolution/module-kit/components/map-gl/mapReady'
import { setSourceData } from '@green-ecolution/module-kit/components/map-gl/setSourceData'
import { wasteBinQueries } from '../../api/queries'
import { binsToGeoJson, FILL_STATE_COLOR_EXPRESSION } from '../../lib/mapStyle'

const PREVIEW_ID = 'preview-waste-bins'

const WastePreviewLayer = () => {
  const map = useMaplibreMap()
  const { data: bins } = useSuspenseQuery(wasteBinQueries.markers())

  useEffect(() => {
    if (!map.getSource(PREVIEW_ID)) {
      map.addSource(PREVIEW_ID, {
        type: 'geojson',
        data: { type: 'FeatureCollection', features: [] },
      })
    }
    if (!map.getLayer(PREVIEW_ID)) {
      map.addLayer({
        id: PREVIEW_ID,
        type: 'circle',
        source: PREVIEW_ID,
        paint: {
          'circle-radius': 7,
          'circle-color': FILL_STATE_COLOR_EXPRESSION,
          'circle-stroke-width': 2,
          'circle-stroke-color': '#ffffff',
        },
      })
    }
    return () => {
      if (!isMapAlive(map)) return
      if (map.getLayer(PREVIEW_ID)) map.removeLayer(PREVIEW_ID)
      if (map.getSource(PREVIEW_ID)) map.removeSource(PREVIEW_ID)
    }
  }, [map])

  useEffect(() => {
    if (!isMapAlive(map)) return
    setSourceData(map.getSource<GeoJSONSource>(PREVIEW_ID), binsToGeoJson(bins))
  }, [map, bins])

  return null
}

export default WastePreviewLayer
