import {
  pathLength,
  vehiclePose,
  type PathPoint,
} from '@green-ecolution/module-kit/components/town/path'
import type { TownModuleParts } from '@green-ecolution/module-kit/components/town/types'
import { WHEELBASE } from '@green-ecolution/module-kit/components/town/VehicleBase'
import { DRIVE_SPEED, type VehicleFrame } from './choreography'
import { depotAt, depotBuilding, parkingBays, tourPath } from './townPlan'

// The rear wheels of `VehicleBase` sit at z -1 and -3. The middle of that tandem is the point
// that does not slide sideways, so the paths below are traced by it, 2 behind the body's centre.
const TANDEM = 2
const HALF_LENGTH = 5.2
const HALF_WIDTH = 1.7

/** Ground units per second next to a berth; half the driving speed, a third makes eight vehicles too slow. */
export const PARKING_SPEED = DRIVE_SPEED / 2
/** Seconds to get up to parking speed, or down from it, when backing. */
const CREEP_RAMP = 1
/** Ground units a vehicle needs to brake from driving speed before it backs into a bay. */
const BRAKE = 10

const TOUR_LENGTH = pathLength(tourPath)
const [, GATE_Z] = tourPath[0]

export interface Manoeuvre {
  seconds: number
  /** Where the body stands at `t` from 0 to 1. */
  poseAt(t: number): PathPoint
  /** Ground distance rolled by `t`, negative while backing, for the wheels. */
  rolledAt(t: number): number
}

type Pose = readonly [x: number, z: number, heading: number]
/** A length along the path and its curvature; positive curvature turns to the right. */
type Segment = readonly [length: number, curvature: number]
/** A length and the speeds at its ends; the speed changes smoothly in between. */
type Speed = readonly [length: number, from: number, to: number]

interface Run {
  start: Pose
  segments: readonly Segment[]
  reverse: boolean
  speeds: readonly Speed[]
}

function advance([x, z, heading]: Pose, [length, curvature]: Segment, backwards: boolean): Pose {
  const step = backwards ? -length : length
  if (Math.abs(curvature) < 1e-9) {
    return [x + Math.sin(heading) * step, z + Math.cos(heading) * step, heading]
  }
  const turned = heading + curvature * step
  return [
    x + (Math.cos(heading) - Math.cos(turned)) / curvature,
    z + (Math.sin(turned) - Math.sin(heading)) / curvature,
    turned,
  ]
}

const along = (start: Pose, segments: readonly Segment[], backwards: boolean) =>
  segments.reduce((pose, segment) => advance(pose, segment, backwards), start)

function poseOn(run: Run, distance: number): Pose {
  let pose = run.start
  let left = distance
  for (const [length, curvature] of run.segments) {
    if (left <= length) return advance(pose, [Math.max(0, left), curvature], run.reverse)
    pose = advance(pose, [length, curvature], run.reverse)
    left -= length
  }
  return pose
}

const runLength = (segments: readonly Segment[]) =>
  segments.reduce((sum, [length]) => sum + length, 0)

const speedSeconds = ([length, from, to]: Speed) => (from + to > 0 ? (2 * length) / (from + to) : 0)

// Distance covered after `seconds` of a stretch whose speed eases from `from` to `to`.
function covered(speed: Speed, seconds: number): number {
  const [length, from, to] = speed
  const total = speedSeconds(speed)
  if (total <= 0) return length
  const u = Math.min(1, Math.max(0, seconds / total))
  return Math.min(length, total * (from * u + (to - from) * (u ** 3 - u ** 4 / 2)))
}

const smoothstep = (u: number) => u * u * (3 - 2 * u)

// The share of a launch spent speeding up, so the first third of it stays at parking speed or
// below: smoothstep reaches PARKING_SPEED / DRIVE_SPEED at `limit`.
const launchShare = (() => {
  const target = PARKING_SPEED / DRIVE_SPEED
  let low = 0
  let high = 1
  for (let step = 0; step < 40; step++) {
    const middle = (low + high) / 2
    if (smoothstep(middle) < target) low = middle
    else high = middle
  }
  return Math.min(1, 1.02 / (3 * low))
})()

/** From standing to driving speed, the speeding up taking `launchShare` of the time. */
function launch(length: number): Speed[] {
  const seconds = length / (DRIVE_SPEED * (1 - launchShare / 2))
  const speeding = (DRIVE_SPEED * launchShare * seconds) / 2
  return [
    [speeding, 0, DRIVE_SPEED],
    [length - speeding, DRIVE_SPEED, DRIVE_SPEED],
  ]
}

const arrival = (length: number): Speed[] =>
  launch(length)
    .reverse()
    .map(([part, from, to]) => [part, to, from])

function creep(length: number): Speed[] {
  const ramp = Math.min((PARKING_SPEED * CREEP_RAMP) / 2, length / 2)
  const top = ramp < (PARKING_SPEED * CREEP_RAMP) / 2 ? (2 * ramp) / CREEP_RAMP : PARKING_SPEED
  return [
    [ramp, 0, top],
    [length - 2 * ramp, top, top],
    [ramp, top, 0],
  ]
}

function brake(length: number): Speed[] {
  const braking = Math.min(length, BRAKE)
  return [
    [length - braking, DRIVE_SPEED, DRIVE_SPEED],
    [braking, DRIVE_SPEED, 0],
  ]
}

function manoeuvre(runs: readonly Run[]): Manoeuvre {
  const pieces = runs.flatMap((run, index) => {
    let at = 0
    return run.speeds
      .filter(([length]) => length > 1e-9)
      .map((speed) => {
        const piece = { run: index, speed, at, seconds: speedSeconds(speed) }
        at += speed[0]
        return piece
      })
  })
  const seconds = pieces.reduce((sum, piece) => sum + piece.seconds, 0)
  const rolledBefore = runs.map((_, index) =>
    runs
      .slice(0, index)
      .reduce((sum, run) => sum + (run.reverse ? -1 : 1) * runLength(run.segments), 0),
  )

  const locate = (t: number) => {
    let left = Math.min(1, Math.max(0, t)) * seconds
    for (const piece of pieces) {
      if (left <= piece.seconds) return { piece, distance: piece.at + covered(piece.speed, left) }
      left -= piece.seconds
    }
    const last = pieces[pieces.length - 1]
    return { piece: last, distance: last.at + last.speed[0] }
  }

  return {
    seconds,
    poseAt(t) {
      const { piece, distance } = locate(t)
      const [x, z, heading] = poseOn(runs[piece.run], distance)
      return { at: [x + Math.sin(heading) * TANDEM, z + Math.cos(heading) * TANDEM], heading }
    },
    rolledAt(t) {
      const { piece, distance } = locate(t)
      return rolledBefore[piece.run] + (runs[piece.run].reverse ? -distance : distance)
    },
  }
}

const tandemOf = ({ at: [x, z], heading }: PathPoint): Pose => [
  x - Math.sin(heading) * TANDEM,
  z - Math.cos(heading) * TANDEM,
  heading,
]

const DEG = Math.PI / 180

/** Where a vehicle coming back leaves the depot road: its tandem this far up the road. */
const ENTER_FROM = -10.5
/** Where a vehicle out of a bay joins the tour, its tandem at the tour's start. */
const BAY_LEAVE_TO = GATE_Z

interface BayShape {
  /** Forward turn into the free ground across the road, then the arc backing into the bay. */
  enter: { swing: number; forward: number; back: number; straight: number }
  /** Out of the bay: a slight left, then right onto the road heading up it, past it and back by `over`. */
  leave: { left: number; leftRadius: number; right: number; over?: number; overRadius?: number }
}

// Chosen so a body keeps clear of the trucks in both other bays, the hall, the houses and the
// edge of the plate at every moment. The tightest gap, 0.17, is the middle bay's way out past
// the truck beside the gate and the hall's corner, which needs the small S at its end.
const bayShapes: Record<number, BayShape> = {
  [-28.5]: {
    enter: { swing: 25 * DEG, forward: 4.5, back: 5.5, straight: 0 },
    leave: { left: 0, leftRadius: 7.5, right: 7.5 },
  },
  [-33.5]: {
    enter: { swing: 43 * DEG, forward: 4.5, back: 4.5, straight: 0 },
    leave: { left: 12 * DEG, leftRadius: 7.5, right: 7.5, over: 5 * DEG, overRadius: 5 },
  },
  [-38.5]: {
    enter: { swing: 79 * DEG, forward: 8.5, back: 8.5, straight: 6 },
    leave: { left: 0, leftRadius: 13, right: 4.5 },
  },
}

function bayEnter(bay: PathPoint, shape: BayShape['enter']): { run: Manoeuvre; start: Pose } {
  const [bx, bz] = tandemOf(bay)
  const { swing, forward, back, straight } = shape
  const turn: Segment[] = [
    [forward * swing, 1 / forward],
    [straight, 0],
  ]
  const backing: Segment = [back * (Math.PI / 2 - swing), -1 / back]
  const reach = along(along([0, 0, Math.PI], turn, false), [backing], true)
  const down = ENTER_FROM + reach[1] - bz
  const start: Pose = [0, ENTER_FROM, Math.PI]
  const forwardSegments: Segment[] = [[down, 0], ...turn]
  const cusp = along(start, forwardSegments, false)
  const backSegments: Segment[] = [backing, [bx - reach[0], 0]]
  return {
    start,
    run: manoeuvre([
      {
        start,
        segments: forwardSegments,
        reverse: false,
        speeds: brake(runLength(forwardSegments)),
      },
      {
        start: cusp,
        segments: backSegments,
        reverse: true,
        speeds: creep(runLength(backSegments)),
      },
    ]),
  }
}

function bayLeave(bay: PathPoint, shape: BayShape['leave']): { run: Manoeuvre; end: Pose } {
  const start = tandemOf(bay)
  const { left, leftRadius, right, over = 0, overRadius = 1 } = shape
  const arcs: Segment[] = [
    [leftRadius * left, -1 / leftRadius],
    [right * (Math.PI / 2 + left + over), 1 / right],
    [overRadius * over, -1 / overRadius],
  ]
  const [ax, az] = along([0, start[1], start[2]], arcs, false)
  const segments: Segment[] = [[start[0] + ax, 0], ...arcs, [Math.max(0, BAY_LEAVE_TO - az), 0]]
  const length = runLength(segments)
  return {
    end: along(start, segments, false),
    run: manoeuvre([{ start, segments, reverse: false, speeds: launch(length) }]),
  }
}

const doorPlane = depotAt[0] + depotBuilding.width / 2
/** Inside the hall, the body's nose at the door. */
const hallPose: Pose = [doorPlane - HALF_LENGTH - TANDEM, depotAt[1], Math.PI / 2]

// Out of the door and left up the road. The truck is straight while its tail crosses the door
// plane, so the turn begins only once the tail is out; it swings past the road's middle and back.
const HALL_EXIT = { turnAt: -0.4, left: 4.5, right: 5 }
// Down the road, a swing to the right side, then hard right into the door, straight while its
// nose crosses the door plane.
const HALL_ENTRY = { straightFrom: 3.4, right: 4.5, left: 4.5 }

function hallExit(): { run: Manoeuvre; end: Pose } {
  const { turnAt, left, right } = HALL_EXIT
  const back = Math.acos((right - turnAt) / (left + right))
  const segments: Segment[] = [
    [turnAt - hallPose[0], 0],
    [left * (Math.PI / 2 + back), -1 / left],
    [right * back, 1 / right],
  ]
  const length = runLength(segments)
  return {
    end: along(hallPose, segments, false),
    run: manoeuvre([{ start: hallPose, segments, reverse: false, speeds: launch(length) }]),
  }
}

function hallEntry(): { run: Manoeuvre; start: Pose } {
  const { straightFrom, right, left } = HALL_ENTRY
  const out = Math.acos((left - straightFrom) / (left + right))
  const arcs: Segment[] = [
    [left * out, -1 / left],
    [right * (Math.PI / 2 + out), 1 / right],
  ]
  const [, dz] = along([0, 0, Math.PI], arcs, false)
  const start: Pose = [0, hallPose[1] - dz, Math.PI]
  // On until its tail is through the door plane.
  const segments: Segment[] = [...arcs, [straightFrom - (doorPlane - (HALF_LENGTH - TANDEM)), 0]]
  const length = runLength(segments)
  return {
    start,
    run: manoeuvre([{ start, segments, reverse: false, speeds: arrival(length) }]),
  }
}

export type Berth = PathPoint | 'hall'

export interface BerthPaths {
  leave: Manoeuvre
  enter: Manoeuvre
  /** Where the vehicle joins the tour and leaves it, as fractions along `tourPath`. */
  from: number
  to: number
  /** Seconds at the end of `enter` and the start of `leave` spent below every hall vehicle's reach. */
  enterApart: number
  leaveApart: number
}

const centreZ = ([, z, heading]: Pose) => z + Math.cos(heading) * TANDEM

// Both ends lie on the depot road, which `tourPath` runs up first and down last.
const joinAt = (end: Pose) => (centreZ(end) - GATE_Z) / TOUR_LENGTH
const leaveAt = (start: Pose) => 1 - (centreZ(start) - GATE_Z) / TOUR_LENGTH

// Body corners measured at this many moments of a manoeuvre; finer than a frame at its speeds.
const MEASURE = 400
/** Room kept between a bay vehicle down the depot and the lowest a hall vehicle reaches. */
const APART = 0.3

// The body's lowest or highest z.
function bodyZ({ at: [, z], heading }: PathPoint, end: 'low' | 'high'): number {
  const reach = Math.abs(Math.cos(heading)) * HALF_LENGTH + Math.abs(Math.sin(heading)) * HALF_WIDTH
  return end === 'low' ? z - reach : z + reach
}

const measured = (move: Manoeuvre) =>
  Array.from({ length: MEASURE + 1 }, (_, index) => move.poseAt(index / MEASURE))

const lowest = (move: Manoeuvre) => Math.min(...measured(move).map((pose) => bodyZ(pose, 'low')))

// Seconds at the start of a manoeuvre, or at its end, with the whole body below `line`.
function secondsBelow(move: Manoeuvre, line: number, atEnd: boolean): number {
  const tops = measured(move).map((pose) => bodyZ(pose, 'high'))
  if (atEnd) tops.reverse()
  const above = tops.findIndex((top) => top >= line)
  const steps = above < 0 ? MEASURE : Math.max(0, above - 1)
  return (steps / MEASURE) * move.seconds
}

function pathsOf(berth: Berth): BerthPaths {
  if (berth === 'hall') {
    const out = hallExit()
    const back = hallEntry()
    return {
      leave: out.run,
      enter: back.run,
      from: joinAt(out.end),
      to: leaveAt(back.start),
      enterApart: 0,
      leaveApart: 0,
    }
  }
  const shape = bayShapes[berth.at[1]] ?? bayShapes[-28.5]
  const out = bayLeave(berth, shape.leave)
  const back = bayEnter(berth, shape.enter)
  const hall = berthPaths('hall')
  return {
    leave: out.run,
    enter: back.run,
    from: joinAt(out.end),
    to: leaveAt(back.start),
    enterApart: secondsBelow(back.run, lowest(hall.leave) - APART, true),
    leaveApart: secondsBelow(out.run, lowest(hall.enter) - APART, false),
  }
}

/**
 * The bays in use for `vehicles` vehicles: every bay while each vehicle has one; with more, the
 * bay beside the gate stays free as room to turn into the hall, where every further vehicle lives.
 */
export const bayLayout = (vehicles: number): readonly PathPoint[] =>
  vehicles <= parkingBays.length ? parkingBays : parkingBays.slice(1)

const cache = new Map<Berth, BerthPaths>()

export function berthPaths(berth: Berth): BerthPaths {
  let paths = cache.get(berth)
  if (!paths) {
    paths = pathsOf(berth)
    cache.set(berth, paths)
  }
  return paths
}

/**
 * Where a vehicle stands: on the tour while it drives, in a manoeuvre while it leaves or comes
 * back, else at its berth; null while it is inside the hall.
 */
export function truckPose(berth: Berth, frame: VehicleFrame): PathPoint | null {
  const paths = berthPaths(berth)
  if (frame.along !== null) return vehiclePose(tourPath, frame.along, WHEELBASE)
  if (frame.sinceStart < paths.leave.seconds) {
    return paths.leave.poseAt(frame.sinceStart / paths.leave.seconds)
  }
  if (frame.sinceReturn < paths.enter.seconds) {
    return paths.enter.poseAt(frame.sinceReturn / paths.enter.seconds)
  }
  return berth === 'hall' ? null : berth
}

/** Ground rolled for the wheels, matching `truckPose`. */
export function truckRolled(berth: Berth, frame: VehicleFrame): number {
  const paths = berthPaths(berth)
  if (frame.along !== null) return frame.along * TOUR_LENGTH
  if (frame.sinceStart < paths.leave.seconds) {
    return paths.leave.rolledAt(frame.sinceStart / paths.leave.seconds)
  }
  if (frame.sinceReturn < paths.enter.seconds) {
    return paths.enter.rolledAt(frame.sinceReturn / paths.enter.seconds)
  }
  return 0
}

interface TruckModule {
  key: string
  parts: Pick<TownModuleParts, 'Truck'>
}

/** The modules that bring a vehicle get a bay each in order, as `bayLayout` deals them; every further one the hall. */
export function baysOf(modules: readonly TruckModule[]): Record<string, Berth> {
  const withTruck = modules.filter(({ parts }) => parts.Truck)
  const bays = bayLayout(withTruck.length)
  return Object.fromEntries(withTruck.map(({ key }, index) => [key, bays[index] ?? 'hall']))
}

/** The bay the first vehicle stands in, which the vehicle step's marker points at. */
export const firstBay = (modules: readonly TruckModule[]): PathPoint =>
  bayLayout(modules.filter(({ parts }) => parts.Truck).length)[0]
