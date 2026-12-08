import { useCallback } from 'react'
import { useNavigate } from '@tanstack/react-router'
import { defineRouteOverlay } from '@green-ecolution/module-kit/components/planning/defineRouteOverlay'
import type { MapPoint } from '@green-ecolution/module-kit/components/map-gl/layers/usePointLayer'
import { fillStateColoring } from '../../lib/mapStyle'
import { useStopBins, type StopBin } from './useStopBins'

const useOpenBin = () => {
  const navigate = useNavigate()
  return useCallback(
    (id: string) => {
      navigate({ to: '/bins/$binId', params: { binId: id } }).catch((error) =>
        console.error('Navigation failed:', error),
      )
    },
    [navigate],
  )
}

const toPoints = (stops: StopBin[]): MapPoint[] =>
  stops.map(({ bin, state }) => ({
    id: bin.id,
    latitude: bin.latitude,
    longitude: bin.longitude,
    properties: { fillState: state?.fillState ?? 'unknown', number: bin.number },
  }))

const BinRouteOverlay = defineRouteOverlay({
  id: 'waste-route-bins',
  useStops: useStopBins,
  toPoints,
  coloring: fillStateColoring,
  useOpenStop: useOpenBin,
})

export default BinRouteOverlay
