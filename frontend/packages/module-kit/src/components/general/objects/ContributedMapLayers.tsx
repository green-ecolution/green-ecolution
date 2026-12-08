import { Suspense } from 'react'
import { useObjectContributions, type ObjectRef } from '../../../modules/objectContributions'

interface ContributedMapLayersProps {
  object: ObjectRef
  bbox?: string
  ids?: string[]
}

/**
 * Mount it before the inventory's own layers: the map stacks layers in mount order. A layer
 * that suspends mounts late and so lands on top.
 */
const ContributedMapLayers = ({ object, bbox, ids }: ContributedMapLayersProps) => {
  const entries = useObjectContributions(object)
  return entries.map(({ manifest, contribution: { MapLayer } }) =>
    MapLayer ? (
      <Suspense key={manifest.key} fallback={null}>
        <MapLayer bbox={bbox} ids={ids} />
      </Suspense>
    ) : null,
  )
}

export default ContributedMapLayers
