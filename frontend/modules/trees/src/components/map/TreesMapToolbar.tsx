import ColoringChoice from '@green-ecolution/module-kit/components/map-gl/objects/ColoringChoice'
import { useContributedColoring } from '@green-ecolution/module-kit/components/map-gl/objects/useContributedColoring'
import { useHasPermission } from '@green-ecolution/module-kit/lib/auth/useHasPermission'
import { neutralColoring } from '../../lib/mapStyle'
import { treeObject } from '../../lib/targets'
import AddTreeButton from './AddTreeButton'

// The toolbar sits outside the map, so it has no viewport; the overview loads the states.
const TreesMapToolbar = () => {
  const { choices, choice, choose } = useContributedColoring(treeObject, undefined, neutralColoring)
  const canCreate = useHasPermission(['tree:create'])
  if (choices.length < 2 && !canCreate) return null

  return (
    <div className="flex shrink-0 items-center justify-end gap-2 px-3 pt-3 lg:px-4">
      <ColoringChoice choices={choices} choice={choice} onChoose={choose} />
      {canCreate && <AddTreeButton />}
    </div>
  )
}

export default TreesMapToolbar
