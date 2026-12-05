import type { GroundPoint } from '@green-ecolution/module-kit/components/town/path'
import type { TownPlot } from '@green-ecolution/module-kit/components/town/types'
import type { TownGround } from './sites'
import { blocks, scenery, type CityBlock, type Scenery } from './townPlan'

export interface TownDressing {
  blocks: readonly CityBlock[]
  scenery: readonly Scenery[]
  /** The claimed plots; the core lays a pad there and leaves the rest to the module. */
  pads: readonly TownPlot[]
}

const onPlot = ([x, z]: GroundPoint, { at, width, depth }: TownPlot) =>
  Math.abs(x - at[0]) <= width / 2 && Math.abs(z - at[1]) <= depth / 2

/** What stands on a plot nobody was dealt stays; a claimed plot is cleared for its module. */
export function townDressing(grounds: readonly TownGround[]): TownDressing {
  const pads = grounds.flatMap(({ plot }) => (plot ? [plot] : []))
  if (pads.length === 0) return { blocks, scenery, pads }
  const free = (point: GroundPoint) => !pads.some((pad) => onPlot(point, pad))
  return {
    blocks: blocks.filter(({ x, z }) => free([x, z])),
    scenery: scenery.filter(({ at }) => free(at)),
    pads,
  }
}
