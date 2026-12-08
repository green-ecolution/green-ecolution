import { useCallback, useMemo } from 'react'
import { useNavigate } from '@tanstack/react-router'
import { useSuspenseQuery } from '@tanstack/react-query'
import MapBackgroundClick from '@green-ecolution/module-kit/components/map-gl/MapBackgroundClick'
import useViewportBBox from '@green-ecolution/module-kit/components/map-gl/hooks/useViewportBBox'
import { usePointLayer } from '@green-ecolution/module-kit/components/map-gl/layers/usePointLayer'
import { useContributedColoring } from '@green-ecolution/module-kit/components/map-gl/objects/useContributedColoring'
import { binQueries } from '../../api/queries'
import { useBinsMapSearch } from '../../lib/mapSearch'
import { binPoints, LAYERS, neutralColoring } from '../../lib/mapStyle'
import { BIN_KIND, BINS } from '../../lib/targets'

const BinsMapOverview = () => {
  const navigate = useNavigate({ from: '/map' })
  const { bin } = useBinsMapSearch()
  const { data: bins } = useSuspenseQuery(binQueries.markers())
  const { swLat, swLng, neLat, neLng } = useViewportBBox()
  const { coloring, decorate } = useContributedColoring(
    { module: BINS, kind: BIN_KIND },
    `${swLat},${swLng},${neLat},${neLng}`,
    neutralColoring,
  )
  const points = useMemo(() => decorate(binPoints(bins, bin)), [decorate, bins, bin])

  const selectBin = useCallback(
    (id: string | undefined) => {
      navigate({ to: '/map', search: (prev) => ({ ...prev, bin: id }) }).catch((error) =>
        console.error('Navigation failed:', error),
      )
    },
    [navigate],
  )

  usePointLayer({ id: LAYERS.bins, points, coloring, onClick: selectBin })

  const closePopup = useCallback(() => {
    if (bin) selectBin(undefined)
  }, [bin, selectBin])

  return <MapBackgroundClick onBackground={closePopup} />
}

export default BinsMapOverview
