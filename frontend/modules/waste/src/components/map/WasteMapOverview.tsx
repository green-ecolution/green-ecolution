import { useCallback, useMemo } from 'react'
import { useNavigate } from '@tanstack/react-router'
import { useSuspenseQuery } from '@tanstack/react-query'
import MapBackgroundClick from '@green-ecolution/module-kit/components/map-gl/MapBackgroundClick'
import { usePointLayer } from '@green-ecolution/module-kit/components/map-gl/layers/usePointLayer'
import { wasteBinQueries } from '../../api/queries'
import { useWasteMapSearch } from '../../lib/mapSearch'
import { binPoints, fillStateColoring, LAYERS } from '../../lib/mapStyle'

const WasteMapOverview = () => {
  const navigate = useNavigate({ from: '/map' })
  const { wasteBin } = useWasteMapSearch()
  const { data: bins } = useSuspenseQuery(wasteBinQueries.markers())
  const points = useMemo(() => binPoints(bins, wasteBin), [bins, wasteBin])

  const selectBin = useCallback(
    (id: string | undefined) => {
      navigate({ to: '/map', search: (prev) => ({ ...prev, wasteBin: id }) }).catch((error) =>
        console.error('Navigation failed:', error),
      )
    },
    [navigate],
  )

  usePointLayer({ id: LAYERS.bins, points, coloring: fillStateColoring, onClick: selectBin })

  const closePopup = useCallback(() => {
    if (wasteBin) selectBin(undefined)
  }, [wasteBin, selectBin])

  return <MapBackgroundClick onBackground={closePopup} />
}

export default WasteMapOverview
