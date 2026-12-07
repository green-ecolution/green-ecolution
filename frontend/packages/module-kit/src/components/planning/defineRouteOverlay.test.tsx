import type { ReactNode } from 'react'
import { describe, it, expect, vi, beforeEach } from 'vitest'
import { render } from '@testing-library/react'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import type { PlanResponse, RouteResponse } from '@green-ecolution/backend-client'
import { planQueries } from '../../api/queries'
import type { MapColoring } from '../map-gl/coloring'

type Options = Parameters<typeof import('../map-gl/layers/usePointLayer').usePointLayer>[0]
const usePointLayer = vi.fn<(options: Options) => void>()
vi.mock('../map-gl/layers/usePointLayer', () => ({
  usePointLayer: (options: Options) => usePointLayer(options),
}))

const { defineRouteOverlay } = await import('./defineRouteOverlay')

const plan = { id: 'p1', stops: ['a'] } as unknown as PlanResponse
const coloring = {} as MapColoring

const stops = (ids: string[]) => ids

const renderOverlay = (route: RouteResponse | null, open = vi.fn()) => {
  const openStop = () => open
  const Overlay = defineRouteOverlay({
    id: 'test-stops',
    useStops: stops,
    toPoints: (ids) => ids.map((id) => ({ id, longitude: 9, latitude: 54 })),
    coloring,
    useOpenStop: openStop,
  })
  const client = new QueryClient()
  client.setQueryData(planQueries.route('p1').queryKey, route)
  const wrapper = ({ children }: { children: ReactNode }) => (
    <QueryClientProvider client={client}>{children}</QueryClientProvider>
  )
  render(<Overlay plan={plan} />, { wrapper })
  return { options: usePointLayer.mock.calls[usePointLayer.mock.calls.length - 1][0], open }
}

describe('defineRouteOverlay', () => {
  beforeEach(() => usePointLayer.mockClear())

  it('fits the stops when the plan has no route', () => {
    const { options } = renderOverlay(null)
    expect(options).toMatchObject({ id: 'test-stops', fit: true, selection: 'stroke', coloring })
    expect(options.points).toEqual([{ id: 'a', longitude: 9, latitude: 54 }])
  })

  it('leaves the fit to the core when a route exists', () => {
    const route = { geometry: { type: 'LineString', coordinates: [[9, 54]] } } as RouteResponse
    expect(renderOverlay(route).options.fit).toBe(false)
  })

  it('opens the stop on click', () => {
    const { options, open } = renderOverlay(null)
    options.onClick?.('a')
    expect(open).toHaveBeenCalledWith('a')
  })
})
