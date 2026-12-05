import { useEffect } from 'react'
import { useSuspenseQuery } from '@tanstack/react-query'
import type { GeoJSONSource } from 'maplibre-gl'
import type { FeatureCollection, Point } from 'geojson'
import { useMaplibreMap } from '@green-ecolution/module-kit/components/map-gl/MapContext'
import { isMapAlive } from '@green-ecolution/module-kit/components/map-gl/mapReady'
import { setSourceData } from '@green-ecolution/module-kit/components/map-gl/setSourceData'
import { clusterQueries } from '../../api/queries'
import { STATUS_COLOR_EXPRESSION } from '../../lib/mapStyle'

const PREVIEW_ID = 'preview-cluster-markers'

const ClusterPreviewLayer = () => {
  const map = useMaplibreMap()
  const { data } = useSuspenseQuery(clusterQueries.markers())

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
          'circle-radius': 8,
          'circle-color': STATUS_COLOR_EXPRESSION,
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
    const features: FeatureCollection<Point> = {
      type: 'FeatureCollection',
      features: data.data.map((cluster) => ({
        type: 'Feature',
        geometry: { type: 'Point', coordinates: [cluster.longitude, cluster.latitude] },
        properties: { status: cluster.wateringStatus },
      })),
    }
    setSourceData(map.getSource<GeoJSONSource>(PREVIEW_ID), features)
  }, [map, data])

  return null
}

export default ClusterPreviewLayer
