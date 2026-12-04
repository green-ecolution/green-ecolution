import { useCallback, useEffect, useRef, useState } from 'react'
import type { GeoJSONSource, Map as MaplibreMap } from 'maplibre-gl'
import { useTranslation } from 'react-i18next'
import { toast } from '@green-ecolution/ui'
import { useMaplibreMap } from '@green-ecolution/module-kit/components/map-gl/MapContext'
import { metersCircle } from '@green-ecolution/module-kit/components/map-gl/metersCircle'
import { isMapAlive } from '@green-ecolution/module-kit/components/map-gl/mapReady'
import { setSourceData } from '@green-ecolution/module-kit/components/map-gl/setSourceData'

const ACCURACY_SOURCE = 'gps-accuracy'
const ACCURACY_FILL = 'gps-accuracy-fill'
const ACCURACY_LINE = 'gps-accuracy-line'
const DOT_SOURCE = 'gps-dot'
const DOT_LAYER = 'gps-dot-layer'
export const GPS_BLUE = '#2563EB'
const CENTER_ZOOM = 16

const ensureLayers = (map: MaplibreMap) => {
  if (map.getSource(ACCURACY_SOURCE)) return
  map.addSource(ACCURACY_SOURCE, {
    type: 'geojson',
    data: { type: 'FeatureCollection', features: [] },
  })
  map.addLayer({
    id: ACCURACY_FILL,
    type: 'fill',
    source: ACCURACY_SOURCE,
    paint: { 'fill-color': GPS_BLUE, 'fill-opacity': 0.12 },
  })
  map.addLayer({
    id: ACCURACY_LINE,
    type: 'line',
    source: ACCURACY_SOURCE,
    paint: { 'line-color': GPS_BLUE, 'line-width': 1.5 },
  })
  map.addSource(DOT_SOURCE, {
    type: 'geojson',
    data: { type: 'FeatureCollection', features: [] },
  })
  map.addLayer({
    id: DOT_LAYER,
    type: 'circle',
    source: DOT_SOURCE,
    paint: {
      'circle-radius': 7,
      'circle-color': GPS_BLUE,
      'circle-stroke-width': 2.5,
      'circle-stroke-color': '#FFFFFF',
    },
  })
}

export const useGpsPosition = () => {
  const { t } = useTranslation(['map', 'common'])
  const map = useMaplibreMap()
  const [active, setActive] = useState(false)
  const watchId = useRef<number | null>(null)
  const following = useRef(false)
  const centered = useRef(false)

  // movestart instead of dragstart so keyboard panning cancels too; our own
  // easeTo moves carry no originalEvent and must not cancel the follow.
  const cancelFollow = useCallback((e: { originalEvent?: unknown }) => {
    if (e.originalEvent) following.current = false
  }, [])

  const stop = useCallback(() => {
    if (watchId.current !== null) {
      navigator.geolocation.clearWatch(watchId.current)
      watchId.current = null
    }
    map.off('movestart', cancelFollow)
    following.current = false
    centered.current = false
    if (isMapAlive(map)) {
      for (const id of [DOT_LAYER, ACCURACY_LINE, ACCURACY_FILL]) {
        if (map.getLayer(id)) map.removeLayer(id)
      }
      for (const id of [DOT_SOURCE, ACCURACY_SOURCE]) {
        if (map.getSource(id)) map.removeSource(id)
      }
    }
    setActive(false)
  }, [map, cancelFollow])

  const handlePosition = useCallback(
    (pos: GeolocationPosition) => {
      if (!isMapAlive(map)) return
      const { longitude, latitude, accuracy } = pos.coords
      const bounds = map.getMaxBounds()
      if (bounds && !bounds.contains([longitude, latitude])) {
        toast.info(t('controls.gpsOutsideMapBounds'))
        stop()
        return
      }
      ensureLayers(map)
      setSourceData(map.getSource<GeoJSONSource>(ACCURACY_SOURCE), {
        type: 'FeatureCollection',
        features: accuracy > 0 ? [metersCircle(longitude, latitude, accuracy)] : [],
      })
      setSourceData(map.getSource<GeoJSONSource>(DOT_SOURCE), {
        type: 'FeatureCollection',
        features: [
          {
            type: 'Feature',
            geometry: { type: 'Point', coordinates: [longitude, latitude] },
            properties: {},
          },
        ],
      })
      // Desktop geolocation often sends a coarse fix first; keep following
      // updates until the user pans away so the camera lands on the refined one.
      if (following.current) {
        if (centered.current) {
          map.easeTo({ center: [longitude, latitude] })
        } else {
          centered.current = true
          map.easeTo({
            center: [longitude, latitude],
            zoom: Math.max(map.getZoom(), CENTER_ZOOM),
          })
        }
      }
    },
    [map, stop, t],
  )

  const start = useCallback(() => {
    if (!('geolocation' in navigator)) {
      toast.error(t('controls.gpsUnsupported'))
      return
    }
    setActive(true)
    following.current = true
    map.on('movestart', cancelFollow)
    watchId.current = navigator.geolocation.watchPosition(
      handlePosition,
      (err) => {
        toast.error(
          err.code === err.PERMISSION_DENIED
            ? t('common:geo.permission.denied.title')
            : t('common:geo.permission.error.title'),
        )
        stop()
      },
      { enableHighAccuracy: true },
    )
  }, [map, cancelFollow, handlePosition, stop, t])

  useEffect(() => stop, [stop])

  const toggle = useCallback(() => {
    if (active) {
      stop()
    } else {
      start()
    }
  }, [active, start, stop])

  return { active, toggle }
}
