import ColoringChoice from '@green-ecolution/module-kit/components/map-gl/objects/ColoringChoice'
import { useContributedColoring } from '@green-ecolution/module-kit/components/map-gl/objects/useContributedColoring'
import { neutralColoring } from '../../lib/mapStyle'
import { treeObject } from '../../lib/targets'

// The toolbar sits outside the map, so it has no viewport; the overview loads the states.
const TreesMapToolbar = () => {
  const { choices, choice, choose } = useContributedColoring(treeObject, undefined, neutralColoring)
  return <ColoringChoice choices={choices} choice={choice} onChoose={choose} />
}

export default TreesMapToolbar
