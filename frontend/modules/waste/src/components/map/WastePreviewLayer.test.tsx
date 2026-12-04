import { describe, expect, it, vi } from 'vitest'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { render } from '@testing-library/react'
import { wasteBinFixtures } from '../../test/handlers'

const setData = vi.fn(() => Promise.resolve())
const layers = new Map<string, unknown>()
const sources = new Map<string, unknown>()
const map = {
  style: {},
  getSource: (id: string) => (sources.has(id) ? { setData } : undefined),
  addSource: (id: string, spec: unknown) => sources.set(id, spec),
  removeSource: (id: string) => sources.delete(id),
  getLayer: (id: string) => layers.get(id),
  addLayer: (spec: { id: string }) => layers.set(spec.id, spec),
  removeLayer: (id: string) => layers.delete(id),
  on: vi.fn(),
}

vi.mock('@green-ecolution/module-kit/components/map-gl/MapContext', () => ({
  useMaplibreMap: () => map,
}))

const { default: WastePreviewLayer } = await import('./WastePreviewLayer')

describe('WastePreviewLayer', () => {
  it('draws prefixed, non-interactive bin markers and removes them on unmount', () => {
    const client = new QueryClient()
    client.setQueryData(['waste-bins', 'markers'], wasteBinFixtures)
    const { unmount } = render(
      <QueryClientProvider client={client}>
        <WastePreviewLayer />
      </QueryClientProvider>,
    )

    expect([...layers.keys()]).toEqual(['preview-waste-bins'])
    expect([...sources.keys()]).toEqual(['preview-waste-bins'])
    expect(setData).toHaveBeenCalled()
    expect(map.on).not.toHaveBeenCalled()

    unmount()
    expect(layers.size).toBe(0)
    expect(sources.size).toBe(0)
  })
})
