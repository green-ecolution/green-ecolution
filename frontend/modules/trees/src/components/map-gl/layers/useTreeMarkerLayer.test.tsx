import { describe, expect, it, vi } from 'vitest'
import { render } from '@testing-library/react'
import type { Map as MaplibreMap } from 'maplibre-gl'
import type { MapColoring } from '@green-ecolution/module-kit/components/map-gl/coloring'
import { MapContext } from '@green-ecolution/module-kit/components/map-gl/MapContext'
import { NEUTRAL_TREE_COLOR } from '../../../lib/mapStyle'

vi.mock('@green-ecolution/module-kit/components/map-gl/mapImages', () => ({
  registerMapImages: (_map: unknown, _images: unknown, onReady: () => void) => {
    onReady()
    return vi.fn()
  },
}))

const { default: useTreeMarkerLayer } = await import('./useTreeMarkerLayer')

const fakeMap = () => {
  const layers = new Map<string, Record<string, unknown>>()
  const sources = new Map<string, unknown>()
  const map = {
    style: {} as unknown,
    getSource: (id: string) =>
      sources.has(id) ? { setData: vi.fn(() => Promise.resolve()) } : undefined,
    addSource: (id: string, spec: unknown) => sources.set(id, spec),
    removeSource: (id: string) => sources.delete(id),
    getLayer: (id: string) => layers.get(id),
    addLayer: (spec: { id: string }) => layers.set(spec.id, spec),
    removeLayer: (id: string) => layers.delete(id),
    on: vi.fn(),
    off: vi.fn(),
    getCanvas: () => ({ style: { cursor: '' } }),
  }
  return { map, layers }
}

const statusColoring: MapColoring = {
  property: 'status',
  fallback: '#A2A2A2',
  groups: [[{ value: 'bad', color: '#E44E4D', labelKey: 'trees:label' }]],
}

const Layer = ({ coloring }: { coloring?: MapColoring }) => {
  useTreeMarkerLayer({
    id: 't',
    trees: [{ id: '1', longitude: 9, latitude: 54 }],
    coloring,
  })
  return null
}

const renderLayer = (coloring?: MapColoring) => {
  const fake = fakeMap()
  render(
    <MapContext value={fake.map as unknown as MaplibreMap}>
      <Layer coloring={coloring} />
    </MapContext>,
  )
  return fake
}

const circleColor = (fake: ReturnType<typeof fakeMap>) =>
  (fake.layers.get('t') as { paint: Record<string, unknown> }).paint['circle-color']

describe('useTreeMarkerLayer', () => {
  it('draws trees with the tree icon and the stroke selection', () => {
    const fake = renderLayer()
    expect([...fake.layers.keys()].sort()).toEqual(['t', 't-icon'])
    const icon = fake.layers.get('t-icon') as { layout: Record<string, unknown> }
    expect(icon.layout['icon-image']).toBe('gec-tree-icon-image')
  })

  it('colors the trees neutral without a coloring', () => {
    expect(circleColor(renderLayer())).toEqual(['to-color', NEUTRAL_TREE_COLOR])
  })

  it('colors the trees by the coloring a caller brings', () => {
    expect(circleColor(renderLayer(statusColoring))).toEqual([
      'match',
      ['get', 'status'],
      'bad',
      '#E44E4D',
      '#A2A2A2',
    ])
  })
})
