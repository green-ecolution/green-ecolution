import { useMemo } from 'react'
import { useSuspenseQuery } from '@tanstack/react-query'
import { usePointLayer } from '@green-ecolution/module-kit/components/map-gl/layers/usePointLayer'
import { binQueries } from '../../api/queries'
import { binPoints, neutralColoring } from '../../lib/mapStyle'

const PREVIEW_ID = 'preview-bins'

const BinsPreviewLayer = () => {
  const { data: bins } = useSuspenseQuery(binQueries.markers())
  const points = useMemo(() => binPoints(bins), [bins])

  usePointLayer({
    id: PREVIEW_ID,
    points,
    coloring: neutralColoring,
    radius: 7,
    selection: 'stroke',
    interactive: false,
  })

  return null
}

export default BinsPreviewLayer
