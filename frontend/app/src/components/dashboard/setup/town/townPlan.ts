import {
  fractionNear,
  roundedPath,
  vehiclePose,
  type GroundPoint,
  type PathPoint,
} from '@green-ecolution/module-kit/components/town/path'
import { ROAD_SURFACE } from '@green-ecolution/module-kit/components/town/measures'
import type { TownSite } from '@green-ecolution/module-kit/components/town/types'
import { WHEELBASE } from '@green-ecolution/module-kit/components/town/VehicleBase'
import { boxCentre, HOVER_ZOOM, screenBox, type Shot, type WorldPoint } from './camera'

// Ground coordinates are [x, z]. The camera looks down from +x and +z, so
// larger sums of the two are nearer to the viewer.
export const plate = { half: 42, radius: 4, thickness: 1.2 } as const

export const roadHeight = ROAD_SURFACE
export const roadWidth = 5
export const centerLine = { width: 0.5, dash: 2.6, gap: 3.2, lift: 0.05 } as const
/** A pale pavement either side of the carriageway, a step below its surface. */
export const kerb = { width: 0.9, drop: 0.08 } as const
export const lawnHeight = 0.08

export const depotBuilding = {
  width: 10,
  depth: 9,
  height: 4.6,
  roofHeight: 1.8,
  door: { width: 4.2, height: 3.6 },
} as const

const HALF_ROAD = roadWidth / 2

export interface Road {
  from: GroundPoint
  to: GroundPoint
}

/** The two faces the camera sees; a door can only be on one of those. */
export type VisibleFace = '+x' | '+z'

export interface CityBlock {
  x: number
  z: number
  width: number
  depth: number
  /** Height of the walls up to the eaves or the parapet. */
  height: number
  floors: number
  roof: 'flat' | 'gable'
  /** Rise of a gable roof above the walls; ignored for a flat roof. */
  roofHeight: number
  /** Index into `blockTones`. */
  tone: number
  door: VisibleFace
}

export interface Lawn {
  x: number
  z: number
  width: number
  depth: number
}

/** A park plant that only dresses the town: a trunk under a round crown. */
export interface Scenery {
  at: GroundPoint
  trunkHeight: number
  crownRadius: number
  dark: boolean
}

// A road that meets another stops where that one's carriageway begins, so no
// two road surfaces lie in the same plane. The main road, the depot road and
// the ring around the park are the landing page's three roads plus two.
export const roads: readonly Road[] = [
  { from: [-plate.half, 0], to: [plate.half, 0] },
  { from: [0, -plate.half], to: [0, -HALF_ROAD] },
  { from: [20, HALF_ROAD], to: [20, plate.half] },
  { from: [-plate.half, 24], to: [20 - HALF_ROAD, 24] },
  { from: [-20, HALF_ROAD], to: [-20, 24 - HALF_ROAD] },
]

/** The depot hall, with its gate towards the depot road. */
export const depotAt: GroundPoint = [-9.4, -24]

const block = (
  x: number,
  z: number,
  width: number,
  depth: number,
  floors: 2 | 3,
  roof: CityBlock['roof'],
  tone: number,
  door: VisibleFace,
): CityBlock => ({
  x,
  z,
  width,
  depth,
  floors,
  height: floors === 3 ? 6.4 : 4.4,
  roof,
  roofHeight: roof === 'gable' ? 1.7 : 0,
  tone,
  door,
})

const townHall = block(-12, -11, 8, 7, 2, 'gable', 2, '+x')
// Off the line from the camera to the depot bays, so its marker never stands on them.
const gatewayRoof = block(34, -10, 11, 9, 2, 'flat', 2, '+z')

// Placed so that no block stands between the camera and a site or the
// vehicle at its stop.
export const blocks: readonly CityBlock[] = [
  block(-26, -30, 12, 10, 2, 'gable', 0, '+z'),
  block(-28, -14, 9, 9, 3, 'flat', 1, '+x'),
  townHall,
  block(20, -18, 13, 10, 3, 'flat', 3, '+z'),
  block(33, -27, 10, 12, 2, 'gable', 0, '+z'),
  block(19, -34, 10, 8, 2, 'gable', 1, '+z'),
  gatewayRoof,
  block(-32, 12, 10, 9, 2, 'gable', 3, '+x'),
  block(37, 12, 8, 9, 2, 'flat', 0, '+z'),
  block(-31, 34, 11, 9, 2, 'flat', 2, '+z'),
  block(-2, 38.5, 10, 6, 2, 'flat', 3, '+z'),
  block(34, 32, 9, 9, 3, 'flat', 1, '+x'),
]

/** The block in the middle that stands for the town hall. */
export const hallAt: GroundPoint = [townHall.x, townHall.z]
export const gatewayAt = [gatewayRoof.x, gatewayRoof.height, gatewayRoof.z] as const

/** The park inside the ring. */
export const lawn: Lawn = { x: 0, z: 12, width: 24, depth: 10 }

export const scenery: readonly Scenery[] = [
  { at: [-5, 15], trunkHeight: 2.6, crownRadius: 1.8, dark: true },
  { at: [0, 13], trunkHeight: 2.4, crownRadius: 1.9, dark: false },
  { at: [4, 9], trunkHeight: 2.2, crownRadius: 1.8, dark: true },
  { at: [8, 13], trunkHeight: 2.5, crownRadius: 2, dark: false },
]

// Out of the depot gate, down the depot road, once round the park and back
// the same way, so a vehicle leaves the depot the way it arrived.
export const tourPath: readonly GroundPoint[] = roundedPath(
  [
    [0, -24],
    [0, 0],
    [20, 0],
    [20, 24],
    [-20, 24],
    [-20, 0],
    [0, 0],
    [0, -24],
  ],
  5,
)

// On the side of the road nearer to the camera, where neither the vehicle nor
// a house hides an object, and none on the depot road, which the tour passes
// twice. In the order the tour passes them.
const siteSpots: readonly GroundPoint[] = [
  [10, 5],
  [25, 9],
  [25, 16],
  [11, 29],
  [0, 29],
  [-11, 29],
  [-15, 12],
  [-10, 5],
]

// Where the vehicles wait for their turn: a row of bays across the depot road
// from the hall, nose to the road. A vehicle goes between its bay and the gate
// along the road, so it never crosses another bay.
/** The painted pad of a bay, set back from the bay point so the vehicle's nose stays off the kerb. */
export const bayPad = { offset: 0.2, length: 10.2, width: 4.4 } as const

// Three bays; a fourth module and every further one shares a bay with an earlier one.
export const parkingBays: readonly PathPoint[] = [-28.5, -33.5, -38.5].map((z) => ({
  at: [8.6, z],
  heading: -Math.PI / 2,
}))

export const SITES: readonly TownSite[] = siteSpots.map((at) => ({
  at,
  stop: vehiclePose(tourPath, fractionNear(tourPath, at), WHEELBASE),
}))

const footprintCorners = (x: number, z: number, width: number, depth: number, y: number) =>
  [-1, 1].flatMap((sx) =>
    [-1, 1].map((sz): WorldPoint => [x + (sx * width) / 2, y, z + (sz * depth) / 2]),
  )

/** What the overview has to show: the plate with its edge and every roof on it. */
export const townBox = screenBox([
  ...footprintCorners(0, 0, plate.half * 2, plate.half * 2, 0),
  ...footprintCorners(0, 0, plate.half * 2, plate.half * 2, -plate.thickness),
  ...blocks.flatMap(({ x, z, width, depth, height, roofHeight }) =>
    footprintCorners(x, z, width, depth, height + roofHeight),
  ),
  ...footprintCorners(
    depotAt[0],
    depotAt[1],
    depotBuilding.width,
    depotBuilding.depth,
    depotBuilding.height + depotBuilding.roofHeight,
  ),
])

export const shots: {
  town: Shot
  depot: Shot
  vehicles: Shot
  gateway: Shot
  hall: Shot
} = {
  town: { at: boxCentre(townBox), zoom: 1 },
  depot: { at: [depotAt[0], 2, depotAt[1]], zoom: HOVER_ZOOM },
  vehicles: { at: [0, 1.5, -28], zoom: HOVER_ZOOM },
  gateway: { at: gatewayAt, zoom: HOVER_ZOOM },
  hall: { at: [hallAt[0], 3, hallAt[1]], zoom: HOVER_ZOOM },
}
