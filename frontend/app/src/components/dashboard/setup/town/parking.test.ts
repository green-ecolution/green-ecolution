import { describe, expect, it } from 'vitest'
import {
  pathLength,
  vehiclePose,
  type GroundPoint,
  type PathPoint,
} from '@green-ecolution/module-kit/components/town/path'
import type { TownPlaceKind } from '@green-ecolution/module-kit/components/town/types'
import { WHEELBASE } from '@green-ecolution/module-kit/components/town/VehicleBase'
import {
  DRIVE_SPEED,
  restingFrame,
  tourFrames,
  tourSchedule,
  type VehicleFrame,
} from './choreography'
import {
  bayLayout,
  baysOf,
  berthPaths,
  firstBay,
  PARKING_SPEED,
  truckPose,
  type Berth,
} from './parking'
import { dealGround, turnsOf, type TourModule } from './sites'
import { blocks, depotAt, depotBuilding, parkingBays, plate, POSTS, tourPath } from './townPlan'

const STEP = 0.05
// The bays in use while vehicles live in the hall.
const hallBays = bayLayout(4)
const HALF_LENGTH = 5.2
const HALF_WIDTH = 1.7
const LENGTH = pathLength(tourPath)
const doorPlane = depotAt[0] + depotBuilding.width / 2

type Quad = readonly GroundPoint[]

const box = (x: number, z: number, width: number, depth: number): Quad => [
  [x - width / 2, z - depth / 2],
  [x + width / 2, z - depth / 2],
  [x + width / 2, z + depth / 2],
  [x - width / 2, z + depth / 2],
]

const body = ({ at: [x, z], heading }: PathPoint): Quad => {
  const [fx, fz] = [Math.sin(heading), Math.cos(heading)]
  const [rx, rz] = [Math.cos(heading), -Math.sin(heading)]
  return [
    [1, 1],
    [1, -1],
    [-1, -1],
    [-1, 1],
  ].map(([along, across]) => [
    x + fx * HALF_LENGTH * along + rx * HALF_WIDTH * across,
    z + fz * HALF_LENGTH * along + rz * HALF_WIDTH * across,
  ])
}

// Separating axis test for two convex quads: true while they share any area.
const overlap = (a: Quad, b: Quad) =>
  [a, b].every((quad) =>
    [0, 1].every((edge) => {
      const [p, q] = [quad[edge], quad[edge + 1]]
      const axis = [p[1] - q[1], q[0] - p[0]]
      const project = (points: Quad) => points.map(([x, z]) => x * axis[0] + z * axis[1])
      const [ap, bp] = [project(a), project(b)]
      return Math.min(...bp) < Math.max(...ap) - 1e-9 && Math.min(...ap) < Math.max(...bp) - 1e-9
    }),
  )

const hall = box(depotAt[0], depotAt[1], depotBuilding.width, depotBuilding.depth)
const houses = [
  ...blocks.map(({ x, z, width, depth }) => box(x, z, width, depth)),
  ...POSTS.map(([x, z]) => box(x, z, 0.6, 0.6)),
]

// Inside the hall only straight through its door, which is wider than a vehicle.
const throughDoor = ({ at: [, z], heading }: PathPoint) =>
  Math.abs(Math.sin(heading)) > 1 - 1e-9 &&
  Math.abs(z - depotAt[1]) < depotBuilding.door.width / 2 - HALF_WIDTH

function hitsGround(pose: PathPoint): string | null {
  const quad = body(pose)
  if (houses.some((house) => overlap(quad, house))) return 'house'
  if (overlap(quad, hall) && !throughDoor(pose)) return 'hall'
  if (quad.some(([x, z]) => Math.max(Math.abs(x), Math.abs(z)) > plate.half)) return 'edge'
  return null
}

const parked = (bay: PathPoint) => body(bay)

// The middle of the rear tandem, the point the manoeuvres trace and the wheels roll at.
const tandem = ({ at: [x, z], heading }: PathPoint): GroundPoint => [
  x - 2 * Math.sin(heading),
  z - 2 * Math.cos(heading),
]
const rolled = (a: PathPoint, b: PathPoint) => {
  const [ta, tb] = [tandem(a), tandem(b)]
  return Math.hypot(tb[0] - ta[0], tb[1] - ta[1])
}

const expectPose = (pose: PathPoint, expected: PathPoint) => {
  expect(pose.at[0]).toBeCloseTo(expected.at[0], 6)
  expect(pose.at[1]).toBeCloseTo(expected.at[1], 6)
  expect(Math.cos(pose.heading - expected.heading)).toBeCloseTo(1, 9)
}

const samples = (seconds: number) =>
  Array.from({ length: Math.ceil(seconds / STEP) + 1 }, (_, index) =>
    Math.min(seconds, index * STEP),
  )

const berths: [string, Berth][] = [
  ['the bay at -28.5', parkingBays[0]],
  ['the bay at -33.5', parkingBays[1]],
  ['the bay at -38.5', parkingBays[2]],
  ['the hall', 'hall'],
]

describe.each(berths)('the way in and out of %s', (_, berth) => {
  const paths = berthPaths(berth)
  // A bay's paths keep clear of trucks in both other bays; a hall vehicle exists only while the
  // bay beside the gate is free.
  const others = (berth === 'hall' ? hallBays : parkingBays.filter((bay) => bay !== berth)).map(
    parked,
  )

  describe.each([
    ['leave', paths.leave],
    ['enter', paths.enter],
  ] as const)('%s', (kind, manoeuvre) => {
    const times = samples(manoeuvre.seconds)
    const poses = times.map((time) => manoeuvre.poseAt(time / manoeuvre.seconds))

    it('takes time and moves continuously, never faster than driving speed', () => {
      expect(manoeuvre.seconds).toBeGreaterThan(0)
      for (let index = 1; index < poses.length; index++) {
        const dt = times[index] - times[index - 1]
        expect(rolled(poses[index - 1], poses[index])).toBeLessThanOrEqual(DRIVE_SPEED * dt + 1e-6)
      }
    })

    it('stays at parking speed in the third next to the berth', () => {
      const near = (time: number) =>
        kind === 'leave' ? time <= manoeuvre.seconds / 3 : time >= (2 * manoeuvre.seconds) / 3
      for (let index = 1; index < poses.length; index++) {
        if (!near(times[index - 1]) || !near(times[index])) continue
        const dt = times[index] - times[index - 1]
        expect(rolled(poses[index - 1], poses[index])).toBeLessThanOrEqual(
          PARKING_SPEED * dt + 1e-6,
        )
      }
    })

    it('rolls along its heading, never sideways, and turns only while it rolls', () => {
      for (let index = 1; index < poses.length; index++) {
        const [a, b] = [poses[index - 1], poses[index]]
        const [ta, tb] = [tandem(a), tandem(b)]
        const moved = Math.hypot(tb[0] - ta[0], tb[1] - ta[1])
        if (moved < 1e-7) {
          expect(Math.abs(b.heading - a.heading)).toBeLessThan(1e-7)
          continue
        }
        const mean = (a.heading + b.heading) / 2
        const sideways = (tb[0] - ta[0]) * Math.cos(mean) - (tb[1] - ta[1]) * Math.sin(mean)
        // A chord across two arcs strays from the mean heading by at most curvature x length².
        expect(Math.abs(sideways)).toBeLessThan(moved ** 2 / 4 + 1e-6)
      }
    })

    it('keeps clear of the other vehicle, the houses, the hall and the edge', () => {
      for (const pose of poses) {
        expect(hitsGround(pose)).toBeNull()
        expect(others.some((other) => overlap(body(pose), other))).toBe(false)
      }
    })
  })

  it('leaves the berth and hands over to the tour where it joins it', () => {
    expectPose(paths.leave.poseAt(1), vehiclePose(tourPath, paths.from, WHEELBASE))
    if (berth === 'hall') {
      const start = paths.leave.poseAt(0)
      expect(start.at[0] + HALF_LENGTH).toBeCloseTo(doorPlane)
      expect(start.at[1]).toBeCloseTo(depotAt[1])
      expect(start.heading).toBeCloseTo(Math.PI / 2)
    } else {
      expectPose(paths.leave.poseAt(0), berth)
    }
  })

  it('takes over from the tour where it leaves it and ends in the berth', () => {
    expectPose(paths.enter.poseAt(0), vehiclePose(tourPath, paths.to, WHEELBASE))
    const end = paths.enter.poseAt(1)
    if (berth === 'hall') {
      expect(Math.sin(end.heading)).toBeCloseTo(-1)
      expect(end.at[0] + HALF_LENGTH).toBeLessThanOrEqual(doorPlane + 1e-6)
    } else {
      expectPose(end, berth)
    }
  })

  it('joins and leaves on the depot road, which the tour drives first and last', () => {
    for (const fraction of [paths.from, 1 - paths.to]) {
      expect(fraction).toBeGreaterThan(0)
      expect(fraction * LENGTH).toBeLessThan(24)
    }
  })
})

describe('truckPose', () => {
  const at = (frame: Partial<VehicleFrame>): VehicleFrame => ({ ...restingFrame(), ...frame })

  it('keeps a vehicle in its bay, and one living in the hall out of sight, between turns', () => {
    expectPose(truckPose(parkingBays[0], at({}))!, parkingBays[0])
    expect(truckPose('hall', at({}))).toBeNull()
  })

  it('follows the tour while the vehicle drives', () => {
    const pose = truckPose(parkingBays[1], at({ along: 0.3, sinceStart: 20, sinceReturn: 50 }))
    expectPose(pose!, vehiclePose(tourPath, 0.3, WHEELBASE))
  })

  it('pulls out while it leaves and parks while it comes back', () => {
    const { leave, enter } = berthPaths(parkingBays[0])
    const leaving = truckPose(parkingBays[0], at({ sinceStart: leave.seconds / 2 }))
    const parking = truckPose(parkingBays[0], at({ sinceReturn: enter.seconds / 2 }))
    expectPose(leaving!, leave.poseAt(0.5))
    expectPose(parking!, enter.poseAt(0.5))
  })
})

describe('baysOf', () => {
  const truck = { Truck: () => null }
  const module = (key: string, parts: { Truck?: () => null }) => ({ key, parts })
  const trucks = (count: number) =>
    Array.from({ length: count }, (_, index) => module(`m${index}`, truck))

  it('gives the bays in order to the modules with a vehicle and none to the others', () => {
    const bays = baysOf([module('a', {}), module('b', truck), module('c', {}), module('d', truck)])

    expect(bays).toEqual({ b: parkingBays[0], d: parkingBays[1] })
  })

  it('uses every bay, the one beside the gate first, while each vehicle has one', () => {
    expect(baysOf(trucks(3))).toEqual({
      m0: parkingBays[0],
      m1: parkingBays[1],
      m2: parkingBays[2],
    })
  })

  it('keeps the bay beside the gate free from four on and sends every further vehicle to the hall', () => {
    expect(hallBays).toEqual(parkingBays.slice(1))

    expect(baysOf(trucks(4))).toEqual({
      m0: parkingBays[1],
      m1: parkingBays[2],
      m2: 'hall',
      m3: 'hall',
    })
  })

  it('points the vehicle step at the first bay in use', () => {
    expect(firstBay([])).toBe(parkingBays[0])
    expect(firstBay(trucks(3))).toBe(parkingBays[0])
    expect(firstBay([module('a', {}), ...trucks(4)])).toBe(parkingBays[1])
  })
})

describe('a bay vehicle down the depot', () => {
  const hall = berthPaths('hall')
  const hallPoses = (move: typeof hall.leave) =>
    samples(move.seconds).map((time) => body(move.poseAt(time / move.seconds)))
  const hallOut = hallPoses(hall.leave)
  const hallIn = hallPoses(hall.enter)
  const apart = (pose: PathPoint, others: Quad[]) => {
    const quad = body(pose)
    return others.every((other) => !overlap(quad, other))
  }

  it.each(hallBays.map((bay) => [bay.at[1], bay] as const))(
    'at %d keeps clear of the whole way out of the hall at the end of its way in',
    (_, bay) => {
      const { enter, enterApart } = berthPaths(bay)
      expect(enterApart).toBeGreaterThan(0)
      for (let time = enter.seconds - enterApart; time <= enter.seconds; time += STEP) {
        expect(apart(enter.poseAt(time / enter.seconds), hallOut)).toBe(true)
      }
    },
  )

  it.each(hallBays.map((bay) => [bay.at[1], bay] as const))(
    'at %d keeps clear of the whole way into the hall at the start of its way out',
    (_, bay) => {
      const { leave, leaveApart } = berthPaths(bay)
      expect(leaveApart).toBeGreaterThan(0)
      for (let time = 0; time <= leaveApart; time += STEP) {
        expect(apart(leave.poseAt(time / leave.seconds), hallIn)).toBe(true)
      }
    },
  )
})

describe('the depot with several vehicles', () => {
  const Truck = () => null
  const town = (places: readonly TownPlaceKind[]): TourModule[] => {
    const shapes = places.map((place, index) => ({ key: `m${index}`, place }))
    const ground = dealGround(shapes)
    return shapes.map(({ key }) => ({
      ...ground[key],
      key,
      sites: ground[key].sites.slice(0, 2),
      done: true,
      parts: { Truck },
    }))
  }
  const kerbs = (count: number) => town(Array.from({ length: count }, () => 'kerb' as const))

  const clashesOf = (modules: TourModule[]) => {
    const turns = turnsOf(modules, true)
    const berthOf = baysOf(modules)
    const { cycle } = tourSchedule(turns, LENGTH)
    const clashes: string[] = []
    for (let time = 0; time <= 2 * cycle; time += STEP) {
      const frames = tourFrames(turns, LENGTH, time)
      const drawn = turns.flatMap(({ module }) => {
        const pose = truckPose(berthOf[module], frames[module])
        return pose ? [{ module, pose, quad: body(pose) }] : []
      })
      for (const { module, pose } of drawn) {
        const hits = hitsGround(pose)
        if (hits) clashes.push(`${time.toFixed(2)} ${module} ${hits}`)
      }
      for (let a = 0; a < drawn.length; a++) {
        for (let b = a + 1; b < drawn.length; b++) {
          if (overlap(drawn[a].quad, drawn[b].quad)) {
            clashes.push(`${time.toFixed(2)} ${drawn[a].module} ${drawn[b].module}`)
          }
        }
      }
    }
    return clashes.slice(0, 40)
  }

  it.each([1, 2, 3, 4, 5, 6, 7, 8])(
    'never draws two of %i vehicles on top of each other',
    (count) => {
      expect(clashesOf(kerbs(count))).toEqual([])
    },
  )

  it('stands every vehicle at or drives from its new berth in the frame the layout changes', () => {
    const three = kerbs(3)
    const four = kerbs(4)
    const turns = turnsOf(three, true)
    const { cycle } = tourSchedule(turns, LENGTH)
    const berthOf = baysOf(four)
    for (let time = 0; time <= cycle; time += 0.5) {
      const frames = tourFrames(turns, LENGTH, time)
      for (const { module } of turns) {
        const pose = truckPose(berthOf[module], frames[module])
        if (pose) expect(pose.at.every(Number.isFinite) && Number.isFinite(pose.heading)).toBe(true)
      }
    }
  })

  it('never draws two on top of each other with a plot and a line module among them', () => {
    const places: TownPlaceKind[] = ['kerb', 'plot', 'kerb', 'line', 'kerb', 'plot', 'kerb', 'kerb']
    expect(clashesOf(town(places))).toEqual([])
  })

  it('serves eight vehicles with two stops each within 130 seconds', () => {
    const turns = turnsOf(kerbs(8), true)
    const { cycle } = tourSchedule(turns, LENGTH)
    const sequential = turns.reduce(
      (sum, turn) =>
        sum +
        turn.leave +
        turn.enter +
        ((turn.to - turn.from) * LENGTH) / DRIVE_SPEED +
        4 * turn.stops.length,
      0,
    )

    expect(turns.every(({ stops }) => stops.length === 2)).toBe(true)
    expect(cycle).toBeLessThanOrEqual(130)
    expect(cycle).toBeLessThan(sequential)
  })
})
