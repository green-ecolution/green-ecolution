import { describe, expect, it, vi } from 'vitest'
import { render } from '@testing-library/react'
import type { Map as MaplibreMap } from 'maplibre-gl'
import { WateringStatus } from '@green-ecolution/backend-client'
import { MapContext } from '@green-ecolution/module-kit/components/map-gl/MapContext'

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

const Layer = () => {
  useTreeMarkerLayer({
    id: 't',
    trees: [{ id: '1', longitude: 9, latitude: 54, status: WateringStatus.Good }],
  })
  return null
}

describe('useTreeMarkerLayer', () => {
  it('draws trees with the tree icon and the stroke selection', () => {
    const fake = fakeMap()
    render(
      <MapContext value={fake.map as unknown as MaplibreMap}>
        <Layer />
      </MapContext>,
    )
    expect([...fake.layers.keys()].sort()).toEqual(['t', 't-icon'])
    const icon = fake.layers.get('t-icon') as { layout: Record<string, unknown> }
    expect(icon.layout['icon-image']).toBe('gec-tree-icon-image')
  })
})
