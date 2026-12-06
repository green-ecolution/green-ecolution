import { describe, expect, it, vi, beforeEach } from 'vitest'
import { render } from '@testing-library/react'
import type { Map as MaplibreMap, MapLayerMouseEvent } from 'maplibre-gl'
import type { I18nKey } from '../../../modules/types'
import type { MapColoring } from '../coloring'
import { MapContext } from '../MapContext'
import type { MapImage } from '../mapImages'

let imageReady: (() => void) | undefined
const cancelImages = vi.fn()
vi.mock('../mapImages', () => ({
  registerMapImages: (_map: unknown, _images: unknown, onReady: () => void) => {
    imageReady = onReady
    return cancelImages
  },
}))

const { usePointLayer } = await import('./usePointLayer')
type Options = Parameters<typeof usePointLayer>[0]

type Handler = (e: MapLayerMouseEvent) => void

const fakeMap = () => {
  const layers = new Map<string, Record<string, unknown>>()
  const sources = new Map<string, unknown>()
  const handlers = new Map<string, Handler>()
  const setData = vi.fn(() => Promise.resolve())
  const canvas = { style: { cursor: '' } }
  const map = {
    style: {} as unknown,
    getSource: (id: string) => (sources.has(id) ? { setData } : undefined),
    addSource: vi.fn((id: string, spec: unknown) => sources.set(id, spec)),
    removeSource: vi.fn((id: string) => sources.delete(id)),
    getLayer: (id: string) => layers.get(id),
    addLayer: vi.fn((spec: { id: string }) => layers.set(spec.id, spec)),
    removeLayer: vi.fn((id: string) => layers.delete(id)),
    on: vi.fn((event: string, layer: string, handler: Handler) => {
      handlers.set(`${event}:${layer}`, handler)
    }),
    off: vi.fn((event: string, layer: string) => {
      handlers.delete(`${event}:${layer}`)
    }),
    getCanvas: () => canvas,
    fitBounds: vi.fn(),
  }
  const fire = (event: string, layer: string, properties?: Record<string, unknown>) =>
    handlers.get(`${event}:${layer}`)?.({
      features: properties ? [{ properties }] : [],
    } as unknown as MapLayerMouseEvent)
  return { map, layers, sources, handlers, setData, canvas, fire }
}

const coloring: MapColoring = {
  property: 'state',
  fallback: '#999',
  groups: [[{ value: 'full', color: '#f00', labelKey: 'x:full' as I18nKey }]],
}

const ICON: MapImage = { id: 'pin', url: 'data:image/svg+xml,' }

const Layer = (options: Options) => {
  usePointLayer(options)
  return null
}

const renderLayer = (fake: ReturnType<typeof fakeMap>, options: Partial<Options> = {}) => {
  const props: Options = { id: 'p', points: [], coloring, ...options }
  const view = render(
    <MapContext value={fake.map as unknown as MaplibreMap}>
      <Layer {...props} />
    </MapContext>,
  )
  return {
    ...view,
    rerenderWith: (next: Partial<Options>) =>
      view.rerender(
        <MapContext value={fake.map as unknown as MaplibreMap}>
          <Layer {...props} {...next} />
        </MapContext>,
      ),
  }
}

beforeEach(() => {
  imageReady = undefined
  cancelImages.mockClear()
})

describe('usePointLayer', () => {
  it('adds source, circle layer and ring layer, and removes all on unmount', () => {
    const fake = fakeMap()
    const { unmount } = renderLayer(fake)

    expect([...fake.sources.keys()]).toEqual(['p'])
    expect([...fake.layers.keys()]).toEqual(['p', 'p-selected'])
    expect(fake.layers.get('p')).toMatchObject({
      type: 'circle',
      source: 'p',
      paint: {
        'circle-radius': 9,
        'circle-color': ['match', ['get', 'state'], 'full', '#f00', '#999'],
        'circle-stroke-width': 2,
        'circle-stroke-color': '#ffffff',
      },
    })
    expect(fake.layers.get('p-selected')).toMatchObject({
      type: 'circle',
      source: 'p',
      paint: {
        'circle-radius': 14,
        'circle-color': 'rgba(0, 0, 0, 0)',
        'circle-stroke-width': 3,
        'circle-stroke-color': '#ffffff',
      },
    })

    unmount()
    expect(fake.layers.size).toBe(0)
    expect(fake.sources.size).toBe(0)
  })

  it('marks selected points by stroke and adds no ring layer with selection stroke', () => {
    const fake = fakeMap()
    renderLayer(fake, { selection: 'stroke', radius: 5, minZoom: 12 })

    expect([...fake.layers.keys()]).toEqual(['p'])
    expect(fake.layers.get('p')).toMatchObject({
      minzoom: 12,
      paint: {
        'circle-radius': 5,
        'circle-stroke-width': ['case', ['boolean', ['get', 'selected'], false], 4, 2],
        'circle-stroke-color': [
          'case',
          ['boolean', ['get', 'selected'], false],
          '#486725',
          '#ffffff',
        ],
      },
    })
  })

  it('does not touch the map on unmount once the map is gone', () => {
    const fake = fakeMap()
    const { unmount } = renderLayer(fake, { icon: { image: ICON, size: 0.5 } })

    fake.map.style = undefined
    expect(() => unmount()).not.toThrow()
    expect(fake.map.removeLayer).not.toHaveBeenCalled()
    expect(fake.map.removeSource).not.toHaveBeenCalled()
    expect(cancelImages).toHaveBeenCalled()
  })

  it('adds the icon layer once the image is ready and not after cleanup', () => {
    const fake = fakeMap()
    const { unmount } = renderLayer(fake, { icon: { image: ICON, size: 0.5 } })

    expect(fake.layers.has('p-icon')).toBe(false)
    imageReady?.()
    expect(fake.layers.get('p-icon')).toMatchObject({
      type: 'symbol',
      source: 'p',
      layout: {
        'icon-image': 'pin',
        'icon-size': 0.5,
        'icon-allow-overlap': true,
        'icon-ignore-placement': true,
      },
      paint: { 'icon-opacity': ['case', ['boolean', ['get', 'disabled'], false], 0.4, 1] },
    })

    unmount()
    expect(fake.layers.size).toBe(0)
    fake.map.addLayer.mockClear()
    imageReady?.()
    expect(fake.map.addLayer).not.toHaveBeenCalled()
  })

  it('writes points with id, coloring property, selected and disabled into the source', () => {
    const fake = fakeMap()
    renderLayer(fake, {
      points: [
        { id: 'a', latitude: 54.1, longitude: 9.1, properties: { state: 'full' }, selected: true },
        { id: 'b', latitude: 54.2, longitude: 9.2, disabled: true },
      ],
    })

    expect(fake.setData).toHaveBeenLastCalledWith({
      type: 'FeatureCollection',
      features: [
        {
          type: 'Feature',
          geometry: { type: 'Point', coordinates: [9.1, 54.1] },
          properties: { id: 'a', state: 'full', selected: true, disabled: false },
        },
        {
          type: 'Feature',
          geometry: { type: 'Point', coordinates: [9.2, 54.2] },
          properties: { id: 'b', selected: false, disabled: true },
        },
      ],
    })
  })

  it('writes the points again when a setup input rebuilds the layer', () => {
    const fake = fakeMap()
    const points = [{ id: 'a', latitude: 54.1, longitude: 9.1 }]
    const { rerenderWith } = renderLayer(fake, { points })
    fake.setData.mockClear()

    rerenderWith({ points, coloring: { ...coloring } })

    expect([...fake.layers.keys()]).toEqual(['p', 'p-selected'])
    expect(fake.setData).toHaveBeenCalledWith({
      type: 'FeatureCollection',
      features: [
        {
          type: 'Feature',
          geometry: { type: 'Point', coordinates: [9.1, 54.1] },
          properties: { id: 'a', selected: false, disabled: false },
        },
      ],
    })
  })

  it('calls onClick for an enabled point and not for a disabled one', () => {
    const fake = fakeMap()
    const onClick = vi.fn()
    const { rerenderWith } = renderLayer(fake, { onClick })

    fake.fire('click', 'p', { id: 'a', disabled: false })
    fake.fire('click', 'p', { id: 'b', disabled: true })
    fake.fire('click', 'p')
    expect(onClick).toHaveBeenCalledTimes(1)
    expect(onClick).toHaveBeenCalledWith('a')

    const next = vi.fn()
    rerenderWith({ onClick: next })
    fake.fire('click', 'p', { id: 'c', disabled: false })
    expect(next).toHaveBeenCalledWith('c')
    expect(onClick).toHaveBeenCalledTimes(1)
  })

  it('sets the cursor to pointer or not-allowed and clears it on leave', () => {
    const fake = fakeMap()
    renderLayer(fake)

    fake.fire('mousemove', 'p', { id: 'a', disabled: false })
    expect(fake.canvas.style.cursor).toBe('pointer')
    fake.fire('mousemove', 'p', { id: 'b', disabled: true })
    expect(fake.canvas.style.cursor).toBe('not-allowed')
    fake.fire('mouseleave', 'p')
    expect(fake.canvas.style.cursor).toBe('')
  })

  it('registers no handlers when interactive is false', () => {
    const fake = fakeMap()
    renderLayer(fake, { interactive: false, onClick: vi.fn() })

    expect(fake.map.on).not.toHaveBeenCalled()
  })

  it('fits the points only when fit is set and points exist', () => {
    const points = [
      { id: 'a', latitude: 54.1, longitude: 9.3 },
      { id: 'b', latitude: 54.2, longitude: 9.2 },
    ]

    const empty = fakeMap()
    renderLayer(empty, { fit: true })
    expect(empty.map.fitBounds).not.toHaveBeenCalled()

    const fitted = fakeMap()
    const { rerenderWith } = renderLayer(fitted, { fit: true, points })
    expect(fitted.map.fitBounds).toHaveBeenCalledWith(
      [
        [9.2, 54.1],
        [9.3, 54.2],
      ],
      { padding: 64, maxZoom: 16 },
    )
    rerenderWith({ points: points.map((point) => ({ ...point })) })
    expect(fitted.map.fitBounds).toHaveBeenCalledTimes(1)

    rerenderWith({ points: [{ ...points[0], latitude: 54.5 }, points[1]] })
    expect(fitted.map.fitBounds).toHaveBeenCalledTimes(2)
    expect(fitted.map.fitBounds).toHaveBeenLastCalledWith(
      [
        [9.2, 54.2],
        [9.3, 54.5],
      ],
      { padding: 64, maxZoom: 16 },
    )

    const unfitted = fakeMap()
    renderLayer(unfitted, { points })
    expect(unfitted.map.fitBounds).not.toHaveBeenCalled()
  })
})
