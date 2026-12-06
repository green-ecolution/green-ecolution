import { useEffect, useMemo } from 'react'
import type {
  ExpressionSpecification,
  GeoJSONSource,
  LngLatBoundsLike,
  MapLayerMouseEvent,
} from 'maplibre-gl'
import type { FeatureCollection, Point } from 'geojson'
import { boundsOf, type GeoPoint } from '../../../lib/geo'
import { colorExpression, type MapColoring } from '../coloring'
import { useMaplibreMap } from '../MapContext'
import { registerMapImages, type MapImage } from '../mapImages'
import { isMapAlive } from '../mapReady'
import { setSourceData } from '../setSourceData'

export interface MapPoint extends GeoPoint {
  id: string
  properties?: Record<string, string | number | boolean>
  selected?: boolean
  disabled?: boolean
}

/**
 * `id` names the source and the circle layer; the icon layer is `${id}-icon`, the
 * ring layer `${id}-selected`. A new identity of `radius`, `icon` or `coloring`
 * rebuilds the layers, so pass stable values.
 */
export interface PointLayerOptions {
  id: string
  points: readonly MapPoint[]
  coloring: MapColoring
  radius?: number | ExpressionSpecification
  minZoom?: number
  icon?: { image: MapImage; size: number | ExpressionSpecification }
  selection?: 'ring' | 'stroke'
  interactive?: boolean
  onClick?: (id: string) => void
  fit?: boolean
}

const FIT_OPTIONS = { padding: 64, maxZoom: 16 }
const SELECTED: ExpressionSpecification = ['boolean', ['get', 'selected'], false]
const DISABLED: ExpressionSpecification = ['boolean', ['get', 'disabled'], false]
const DIMMED: ExpressionSpecification = ['case', DISABLED, 0.4, 1]

const toFeatureCollection = (points: readonly MapPoint[]): FeatureCollection<Point> => ({
  type: 'FeatureCollection',
  features: points.map((point) => ({
    type: 'Feature',
    geometry: { type: 'Point', coordinates: [point.longitude, point.latitude] },
    properties: {
      ...point.properties,
      id: point.id,
      selected: point.selected ?? false,
      disabled: point.disabled ?? false,
    },
  })),
})

export const usePointLayer = ({
  id,
  points,
  coloring,
  radius = 9,
  minZoom,
  icon,
  selection = 'ring',
  interactive = true,
  onClick,
  fit = false,
}: PointLayerOptions): void => {
  const map = useMaplibreMap()
  const iconImage = icon?.image
  const iconSize = icon?.size

  useEffect(() => {
    const iconLayerId = `${id}-icon`
    const ringLayerId = `${id}-selected`
    const zoom = minZoom != null ? { minzoom: minZoom } : {}

    if (!map.getSource(id)) {
      map.addSource(id, { type: 'geojson', data: { type: 'FeatureCollection', features: [] } })
    }
    if (!map.getLayer(id)) {
      map.addLayer({
        id,
        type: 'circle',
        source: id,
        ...zoom,
        paint: {
          'circle-radius': radius,
          'circle-color': colorExpression(coloring),
          'circle-opacity': DIMMED,
          'circle-stroke-width': selection === 'stroke' ? ['case', SELECTED, 4, 2] : 2,
          'circle-stroke-color':
            selection === 'stroke' ? ['case', SELECTED, '#486725', '#ffffff'] : '#ffffff',
        },
      })
    }
    if (selection === 'ring' && !map.getLayer(ringLayerId)) {
      map.addLayer({
        id: ringLayerId,
        type: 'circle',
        source: id,
        ...zoom,
        filter: SELECTED,
        paint: {
          'circle-radius': 14,
          'circle-color': 'rgba(0, 0, 0, 0)',
          'circle-stroke-width': 3,
          'circle-stroke-color': '#ffffff',
        },
      })
    }

    let active = true
    const addIconLayer = () => {
      if (!active || !iconImage || iconSize == null || map.getLayer(iconLayerId)) return
      map.addLayer(
        {
          id: iconLayerId,
          type: 'symbol',
          source: id,
          ...zoom,
          layout: {
            'icon-image': iconImage.id,
            'icon-size': iconSize,
            'icon-allow-overlap': true,
            'icon-ignore-placement': true,
          },
          paint: { 'icon-opacity': DIMMED },
        },
        map.getLayer(ringLayerId) ? ringLayerId : undefined,
      )
    }
    const cancelImages = iconImage ? registerMapImages(map, [iconImage], addIconLayer) : undefined

    return () => {
      active = false
      cancelImages?.()
      if (!isMapAlive(map)) return
      for (const layerId of [iconLayerId, ringLayerId, id]) {
        if (map.getLayer(layerId)) map.removeLayer(layerId)
      }
      if (map.getSource(id)) map.removeSource(id)
    }
  }, [map, id, radius, minZoom, iconImage, iconSize, selection, coloring])

  const data = useMemo(() => toFeatureCollection(points), [points])

  // The setup inputs are listed because a rebuild re-creates the source empty.
  useEffect(() => {
    if (!isMapAlive(map)) return
    setSourceData(map.getSource<GeoJSONSource>(id), data)
  }, [map, id, data, radius, minZoom, iconImage, iconSize, selection, coloring])

  // Keyed by content so a re-render with equal points does not pull the view back.
  const fitKey = useMemo(() => {
    const bounds = fit ? boundsOf(points) : undefined
    return bounds ? JSON.stringify(bounds) : undefined
  }, [fit, points])

  useEffect(() => {
    if (!fitKey || !isMapAlive(map)) return
    map.fitBounds(JSON.parse(fitKey) as LngLatBoundsLike, FIT_OPTIONS)
  }, [map, fitKey])

  useEffect(() => {
    if (!interactive) return
    const onMove = (e: MapLayerMouseEvent) => {
      const disabled = Boolean(e.features?.[0]?.properties?.disabled)
      map.getCanvas().style.cursor = disabled ? 'not-allowed' : 'pointer'
    }
    const onLeave = () => {
      map.getCanvas().style.cursor = ''
    }
    map.on('mousemove', id, onMove)
    map.on('mouseleave', id, onLeave)
    return () => {
      map.off('mousemove', id, onMove)
      map.off('mouseleave', id, onLeave)
    }
  }, [map, id, interactive])

  useEffect(() => {
    if (!interactive) return
    const handleClick = (e: MapLayerMouseEvent) => {
      const feature = e.features?.[0]
      if (!feature || feature.properties?.disabled) return
      onClick?.(feature.properties?.id as string)
    }
    map.on('click', id, handleClick)
    return () => {
      map.off('click', id, handleClick)
    }
  }, [map, id, interactive, onClick])
}
