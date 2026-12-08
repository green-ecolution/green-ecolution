import { Suspense } from 'react'
import { useObjectContributions, type ObjectRef } from '../../../modules/objectContributions'
import type { ContributedMapLayerProps } from '../../../modules/types'

interface ContributedMapLayersProps extends ContributedMapLayerProps {
  object: ObjectRef
}

/** `beforeId` is the inventory's lowest layer; the tasks add theirs below it, whenever they mount. */
const ContributedMapLayers = ({ object, bbox, ids, beforeId }: ContributedMapLayersProps) => {
  const entries = useObjectContributions(object)
  return entries.map(({ manifest, contribution: { MapLayer } }) =>
    MapLayer ? (
      <Suspense key={manifest.key} fallback={null}>
        <MapLayer bbox={bbox} ids={ids} beforeId={beforeId} />
      </Suspense>
    ) : null,
  )
}

export default ContributedMapLayers
