import {
  pathLength,
  pointAlong,
  vehiclePose,
  type GroundPoint,
  type PathPoint,
} from '@green-ecolution/module-kit/components/town/path'
import type { TownModuleParts } from '@green-ecolution/module-kit/components/town/types'
import { WHEELBASE } from '@green-ecolution/module-kit/components/town/VehicleBase'
import { DEPOT_SECONDS, type TourFrame } from './choreography'
import { parkingBays, tourPath } from './townPlan'

const leaving = vehiclePose(tourPath, 0, WHEELBASE)
const arriving = vehiclePose(tourPath, 1, WHEELBASE)
/** The depot pause splits in two: the vehicle back from its turn clears the gate first. */
const SHUFFLE = DEPOT_SECONDS / 2

const clamp01 = (value: number) => Math.min(1, Math.max(0, value))
const easeInOut = (t: number) => (t < 0.5 ? 4 * t * t * t : 1 - (-2 * t + 2) ** 3 / 2)
const shortestTurn = (from: number, to: number) => {
  const full = 2 * Math.PI
  return ((((to - from + Math.PI) % full) + full) % full) - Math.PI
}

/** Along the road to level with the bay, then across into it; turning over the whole way. */
function shuffle(from: PathPoint, via: GroundPoint, to: PathPoint, t: number): PathPoint {
  const share = easeInOut(clamp01(t))
  const route: GroundPoint[] = [from.at, via, to.at]
  const { at } = pathLength(route) === 0 ? { at: from.at } : pointAlong(route, share)
  return { at, heading: from.heading + shortestTurn(from.heading, to.heading) * share }
}

export interface TruckTurn {
  frame: TourFrame
  /** The module whose turn ended when the current one began. */
  previous: string | null
  /** Seconds since the current turn began. */
  sinceTurn: number
}

/**
 * Where a module's vehicle stands: on the tour while it drives, else in its
 * bay. In the depot pause the one back from its turn pulls into its bay
 * before the next one pulls out of its own, so the two never meet at the gate.
 */
export function truckPose(module: string, bay: PathPoint, turn: TruckTurn): PathPoint {
  const { frame, previous, sinceTurn } = turn
  const mine = frame.module === module
  const level: GroundPoint = [leaving.at[0], bay.at[1]]
  if (mine && frame.along > 0) return vehiclePose(tourPath, frame.along, WHEELBASE)
  if (previous === module && sinceTurn < SHUFFLE) {
    return shuffle(arriving, level, bay, sinceTurn / SHUFFLE)
  }
  if (mine) return shuffle(bay, level, leaving, (sinceTurn - SHUFFLE) / SHUFFLE)
  return bay
}

/** The bays go to the modules that bring a vehicle, in order; past the last bay they start over. */
export function baysOf(
  modules: readonly { key: string; parts: Pick<TownModuleParts, 'Truck'> }[],
): Record<string, PathPoint> {
  const bays: Record<string, PathPoint> = {}
  let next = 0
  for (const { key, parts } of modules) {
    if (!parts.Truck) continue
    bays[key] = parkingBays[next % parkingBays.length]
    next++
  }
  return bays
}
