import { useMemo, type ComponentType } from 'react'
import { useSuspenseQuery } from '@tanstack/react-query'
import type { PlanResponse } from '@green-ecolution/backend-client'
import { planQueries } from '../../api/queries'
import type { MapColoring } from '../map-gl/coloring'
import { usePointLayer, type MapPoint } from '../map-gl/layers/usePointLayer'

interface RouteOverlayConfig<T> {
  id: string
  useStops: (stopIds: string[]) => T[]
  toPoints: (items: T[]) => MapPoint[]
  coloring: MapColoring
  useOpenStop: () => (id: string) => void
}

/** Draws the plan's stops above the core's route; a plan without a route is framed on its stops. */
export const defineRouteOverlay = <T,>({
  id,
  useStops,
  toPoints,
  coloring,
  useOpenStop,
}: RouteOverlayConfig<T>): ComponentType<{ plan: PlanResponse }> => {
  const RouteOverlay = ({ plan }: { plan: PlanResponse }) => {
    const items = useStops(plan.stops)
    const { data: route } = useSuspenseQuery(planQueries.route(plan.id))
    const hasRoute = Boolean(route?.geometry.coordinates.length)
    const points = useMemo(() => toPoints(items), [items])
    const openStop = useOpenStop()

    usePointLayer({
      id,
      points,
      coloring,
      selection: 'stroke',
      onClick: openStop,
      fit: !hasRoute,
    })

    return null
  }
  return RouteOverlay
}
