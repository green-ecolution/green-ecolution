import { useCallback, useMemo } from 'react'
import { useSuspenseQuery } from '@tanstack/react-query'
import { useNavigate } from '@tanstack/react-router'
import type { PlanResponse } from '@green-ecolution/backend-client'
import { planQueries } from '@green-ecolution/module-kit/api/queries'
import { usePointLayer } from '@green-ecolution/module-kit/components/map-gl/layers/usePointLayer'
import { wasteBinQueries } from '../../api/queries'
import { binPoints, fillStateColoring } from '../../lib/mapStyle'

/** Draws the plan's bins above the core's route; a plan without a route is framed on its bins. */
const BinRouteOverlay = ({ plan }: { plan: PlanResponse }) => {
  const navigate = useNavigate()
  const { data: bins } = useSuspenseQuery(wasteBinQueries.byIds(plan.stops))
  const { data: route } = useSuspenseQuery(planQueries.route(plan.id))
  const hasRoute = Boolean(route?.geometry.coordinates.length)
  const points = useMemo(() => binPoints(bins), [bins])

  const openBin = useCallback(
    (id: string) => {
      navigate({ to: '/waste-bins/$wasteBinId', params: { wasteBinId: id } }).catch((error) =>
        console.error('Navigation failed:', error),
      )
    },
    [navigate],
  )

  usePointLayer({
    id: 'waste-route-bins',
    points,
    coloring: fillStateColoring,
    selection: 'stroke',
    onClick: openBin,
    fit: !hasRoute,
  })

  return null
}

export default BinRouteOverlay
