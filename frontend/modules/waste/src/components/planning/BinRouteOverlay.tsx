import { useCallback } from 'react'
import { useSuspenseQuery } from '@tanstack/react-query'
import { useNavigate } from '@tanstack/react-router'
import { defineRouteOverlay } from '@green-ecolution/module-kit/components/planning/defineRouteOverlay'
import { wasteBinQueries } from '../../api/queries'
import { binPoints, fillStateColoring } from '../../lib/mapStyle'

const useOpenBin = () => {
  const navigate = useNavigate()
  return useCallback(
    (id: string) => {
      navigate({ to: '/waste-bins/$wasteBinId', params: { wasteBinId: id } }).catch((error) =>
        console.error('Navigation failed:', error),
      )
    },
    [navigate],
  )
}

const BinRouteOverlay = defineRouteOverlay({
  id: 'waste-route-bins',
  useStops: (stopIds) => useSuspenseQuery(wasteBinQueries.byIds(stopIds)).data,
  toPoints: binPoints,
  coloring: fillStateColoring,
  useOpenStop: useOpenBin,
})

export default BinRouteOverlay
