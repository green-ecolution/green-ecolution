import { useMemo } from 'react'
import { useSuspenseQuery } from '@tanstack/react-query'
import { usePointLayer } from '@green-ecolution/module-kit/components/map-gl/layers/usePointLayer'
import { wasteBinQueries } from '../../api/queries'
import { binPoints, fillStateColoring } from '../../lib/mapStyle'

const PREVIEW_ID = 'preview-waste-bins'

const WastePreviewLayer = () => {
  const { data: bins } = useSuspenseQuery(wasteBinQueries.markers())
  const points = useMemo(() => binPoints(bins), [bins])

  usePointLayer({
    id: PREVIEW_ID,
    points,
    coloring: fillStateColoring,
    radius: 7,
    selection: 'stroke',
    interactive: false,
  })

  return null
}

export default WastePreviewLayer
