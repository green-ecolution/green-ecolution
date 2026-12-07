import type { ReactNode } from 'react'
import { describe, it, expect, vi } from 'vitest'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import type { Map as MaplibreMap } from 'maplibre-gl'
import type { RouteResponse } from '@green-ecolution/backend-client'
import { renderHook } from '../../testing/utils'
import { planQueries } from '../../api/queries'
import { MapContext } from '../map-gl/MapContext'
import useFitStopsWithoutRoute from './useFitStopsWithoutRoute'

const PLAN_ID = '0190c0de-0000-7000-8000-000000000001'
const POINTS = [
  { longitude: 9.4, latitude: 54.7 },
  { longitude: 9.5, latitude: 54.8 },
]

const renderFit = (route: RouteResponse | null, points = POINTS) => {
  const fitBounds = vi.fn()
  const map = { style: {}, fitBounds } as unknown as MaplibreMap
  const client = new QueryClient()
  client.setQueryData(planQueries.route(PLAN_ID).queryKey, route)
  const wrapper = ({ children }: { children: ReactNode }) => (
    <QueryClientProvider client={client}>
      <MapContext value={map}>{children}</MapContext>
    </QueryClientProvider>
  )
  renderHook(() => useFitStopsWithoutRoute(PLAN_ID, points), { wrapper })
  return fitBounds
}

describe('useFitStopsWithoutRoute', () => {
  it('frames the stops when the plan has no route', () => {
    expect(renderFit(null)).toHaveBeenCalledWith(
      [
        [9.4, 54.7],
        [9.5, 54.8],
      ],
      { padding: 64, maxZoom: 16 },
    )
  })

  it('leaves the framing to the core when a route exists', () => {
    const route = {
      geometry: { type: 'LineString', coordinates: [[9.4, 54.7]] },
    } as RouteResponse
    expect(renderFit(route)).not.toHaveBeenCalled()
  })

  it('does not fit without points', () => {
    expect(renderFit(null, [])).not.toHaveBeenCalled()
  })
})
