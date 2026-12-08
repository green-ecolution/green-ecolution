import ColoringChoice from '@green-ecolution/module-kit/components/map-gl/objects/ColoringChoice'
import { useContributedColoring } from '@green-ecolution/module-kit/components/map-gl/objects/useContributedColoring'
import { neutralColoring } from '../../lib/mapStyle'
import { BIN_KIND, BINS } from '../../lib/targets'

// The toolbar sits outside the map, so it has no viewport; the overview loads the states.
const BinsMapToolbar = () => {
  const { choices, choice, choose } = useContributedColoring(
    { module: BINS, kind: BIN_KIND },
    undefined,
    neutralColoring,
  )
  return <ColoringChoice choices={choices} choice={choice} onChoose={choose} />
}

export default BinsMapToolbar
