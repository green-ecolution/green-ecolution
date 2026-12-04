import { describe, expect, it } from 'vitest'
import {
  fractionNear,
  pointAlong,
  vehiclePose,
  type GroundPoint,
  type PathPoint,
} from '@green-ecolution/module-kit/components/town/path'
import { SITE_ROAD_CLEARANCE } from '@green-ecolution/module-kit/components/town/measures'
import { WHEELBASE } from '@green-ecolution/module-kit/components/town/VehicleBase'
import { OVERVIEW_MARGIN, overviewZoom, screenBox } from './camera'
import {
  bayPad,
  blocks,
  depotAt,
  depotBuilding,
  gatewayAt,
  hallAt,
  kerb,
  lawn,
  parkingBays,
  plate,
  PLOTS,
  POST_SPACING,
  POSTS,
  roads,
  roadWidth,
  scenery,
  shots,
  SITES,
  tourPath,
  townBox,
  type Road,
} from './townPlan'

type Point = readonly [number, number, number]

interface Box {
  min: Point
  max: Point
}

// What a site has to have room for: about 2 wide and up to 5 high.
const OBJECT_HALF = 1
const OBJECT_HEIGHT = 5
// The body on the VehicleBase, as wide as its bed and a little higher than its cab.
const TRUCK = { halfWidth: 1.7, halfLength: 5.2, height: 4 } as const

const VIEW: Point = [1, 1, 1]

/** Whether the ray from `from` towards the camera passes through `box`. */
function hits(from: Point, box: Box, direction: Point = VIEW): boolean {
  let near = 0
  let far = Infinity
  for (let axis = 0; axis < 3; axis++) {
    // Parallel to this slab, the ray stays inside it or never enters it.
    if (direction[axis] === 0) {
      if (from[axis] < box.min[axis] || from[axis] > box.max[axis]) return false
      continue
    }
    const low = (box.min[axis] - from[axis]) / direction[axis]
    const high = (box.max[axis] - from[axis]) / direction[axis]
    near = Math.max(near, Math.min(low, high))
    far = Math.min(far, Math.max(low, high))
  }
  return near < far
}

const footprint = (x: number, z: number, width: number, depth: number, height: number): Box => ({
  min: [x - width / 2, 0, z - depth / 2],
  max: [x + width / 2, height, z + depth / 2],
})

const occluders: Box[] = [
  ...blocks.map((block) =>
    footprint(block.x, block.z, block.width, block.depth, block.height + block.roofHeight),
  ),
  footprint(
    depotAt[0],
    depotAt[1],
    depotBuilding.width,
    depotBuilding.depth,
    depotBuilding.height + depotBuilding.roofHeight,
  ),
  // The crown's lobes reach a little past its radius.
  ...scenery.map(({ at: [x, z], trunkHeight, crownRadius }) => {
    const centre = trunkHeight + crownRadius * 0.65
    return {
      min: [x - crownRadius * 1.3, centre - crownRadius, z - crownRadius * 1.3],
      max: [x + crownRadius * 1.3, centre + crownRadius * 1.2, z + crownRadius * 1.3],
    } satisfies Box
  }),
]

const visible = (point: Point) => occluders.every((box) => !hits(point, box))

/** The points of a site's object that have to show. */
function objectPoints([x, z]: GroundPoint): Point[] {
  return [
    [x, 0.2, z],
    [x, OBJECT_HEIGHT / 2, z],
    [x, OBJECT_HEIGHT, z],
    ...[-OBJECT_HALF, OBJECT_HALF].flatMap((dx) =>
      [-OBJECT_HALF, OBJECT_HALF].map((dz): Point => [x + dx, 0.2, z + dz]),
    ),
  ]
}

// A road covers its kerbs too, and runs on under the crossing road's carriageway.
function distanceToRoad([x, z]: GroundPoint, road: Road): number {
  const [fromX, fromZ] = road.from
  const [toX, toZ] = road.to
  const dx = Math.max(Math.min(fromX, toX) - x, 0, x - Math.max(fromX, toX))
  const dz = Math.max(Math.min(fromZ, toZ) - z, 0, z - Math.max(fromZ, toZ))
  return Math.hypot(dx, dz)
}

const roadReach = roadWidth / 2 + kerb.width

function distanceToPath(point: GroundPoint): number {
  let best = Infinity
  for (let i = 1; i < tourPath.length; i++) {
    const [ax, az] = tourPath[i - 1]
    const [bx, bz] = tourPath[i]
    const length = Math.hypot(bx - ax, bz - az)
    const share =
      length === 0
        ? 0
        : Math.min(
            1,
            Math.max(0, ((point[0] - ax) * (bx - ax) + (point[1] - az) * (bz - az)) / length ** 2),
          )
    best = Math.min(
      best,
      Math.hypot(ax + (bx - ax) * share - point[0], az + (bz - az) * share - point[1]),
    )
  }
  return best
}

const overlaps = (a: Box, b: Box) =>
  [0, 2].every((axis) => a.min[axis] < b.max[axis] && b.min[axis] < a.max[axis])

const blockBoxes = blocks.map((block) => footprint(block.x, block.z, block.width, block.depth, 1))
const depotBox = footprint(depotAt[0], depotAt[1], depotBuilding.width, depotBuilding.depth, 1)
const lawnBox = footprint(lawn.x, lawn.z, lawn.width, lawn.depth, 1)
const siteBox = ([x, z]: GroundPoint) =>
  footprint(x, z, OBJECT_HALF * 2 + 1, OBJECT_HALF * 2 + 1, 1)

const onPlate = (box: Box) =>
  [0, 2].every((axis) => box.min[axis] >= -plate.half && box.max[axis] <= plate.half)

describe('the ray test', () => {
  const box: Box = { min: [0, 0, 0], max: [2, 2, 2] }

  it('follows a ray that runs parallel to one axis', () => {
    expect(hits([1, 1, -5], box, [0, 0, 1])).toBe(true)
    // On the face's plane the slab test divides 0 by 0.
    expect(hits([0, 1, -5], box, [0, 0, 1])).toBe(true)
    expect(hits([3, 1, -5], box, [0, 0, 1])).toBe(false)
    expect(hits([1, 1, 5], box, [0, 0, 1])).toBe(false)
  })
})

describe('the roads', () => {
  it('run along x or along z', () => {
    for (const { from, to } of roads) expect(from[0] === to[0] || from[1] === to[1]).toBe(true)
  })

  it('stay on the plate', () => {
    for (const { from, to } of roads) {
      for (const coordinate of [...from, ...to]) {
        expect(Math.abs(coordinate)).toBeLessThanOrEqual(plate.half)
      }
    }
  })
})

describe('the tour', () => {
  it('is a loop that starts and ends at the depot gate', () => {
    expect(tourPath[0]).toEqual(tourPath[tourPath.length - 1])
    const [x, z] = tourPath[0]
    expect(Math.hypot(x - depotAt[0], z - depotAt[1])).toBeLessThan(depotBuilding.width)
  })

  it('stays on the carriageway of a road', () => {
    for (const point of tourPath) {
      expect(Math.min(...roads.map((road) => distanceToRoad(point, road)))).toBeLessThanOrEqual(
        roadWidth / 2,
      )
    }
  })
})

describe('the sites', () => {
  it('are at least eight', () => {
    expect(SITES.length).toBeGreaterThanOrEqual(8)
  })

  it('are sixteen, with the eight spots of the town as it was at the even places', () => {
    expect(SITES).toHaveLength(16)
    expect(SITES.filter((_, index) => index % 2 === 0).map(({ at }) => at)).toEqual([
      [10, 5],
      [25, 9],
      [25, 16],
      [11, 29],
      [0, 29],
      [-11, 29],
      [-15, 12],
      [-10, 5],
    ])
  })

  it.each(SITES.map((site, index) => [index, site] as const))(
    'site %i has its gutter on the carriageway at the kerb, between its stop and itself',
    (_, { at, gutter, stop }) => {
      const nearest = (point: GroundPoint) =>
        Math.min(...roads.map((road) => distanceToRoad(point, road)))
      const length = Math.hypot(at[0] - stop.at[0], at[1] - stop.at[1])
      const toGutter = Math.hypot(gutter[0] - stop.at[0], gutter[1] - stop.at[1])
      const fromGutter = Math.hypot(at[0] - gutter[0], at[1] - gutter[1])
      expect(toGutter + fromGutter).toBeCloseTo(length)
      expect(nearest(gutter)).toBeLessThanOrEqual(roadWidth / 2)
      const beyond: GroundPoint = [
        gutter[0] + (at[0] - gutter[0]) / fromGutter,
        gutter[1] + (at[1] - gutter[1]) / fromGutter,
      ]
      expect(nearest(beyond)).toBeGreaterThan(roadWidth / 2)
    },
  )

  it('come in the order the tour passes them', () => {
    const fractions = SITES.map((site) => fractionNear(tourPath, site.at))
    expect(fractions).toEqual([...fractions].sort((a, b) => a - b))
    expect(new Set(fractions).size).toBe(fractions.length)
  })

  it.each(SITES.map((site, index) => [index, site] as const))(
    'site %i has its stop on the tour, nearest to it',
    (_, site) => {
      expect(site.stop).toEqual(vehiclePose(tourPath, fractionNear(tourPath, site.at), WHEELBASE))
      expect(distanceToPath(site.stop.at)).toBeLessThan(0.3)
    },
  )

  it.each(SITES.map((site, index) => [index, site] as const))(
    'site %i stands beside the road, clear of the kerb',
    (_, { at, stop }) => {
      const distance = Math.hypot(at[0] - stop.at[0], at[1] - stop.at[1])
      expect(distance).toBeGreaterThanOrEqual(roadReach + OBJECT_HALF)
      expect(distance).toBeLessThan(6)
      for (const road of roads) {
        expect(distanceToRoad(at, road)).toBeGreaterThanOrEqual(roadReach + OBJECT_HALF)
      }
    },
  )

  it.each(SITES.map((site, index) => [index, site] as const))(
    'site %i leaves the room the modules count on between it and every carriageway',
    (_, { at }) => {
      for (const road of roads) {
        expect(distanceToRoad(at, road) - roadWidth / 2).toBeGreaterThanOrEqual(SITE_ROAD_CLEARANCE)
      }
    },
  )

  it.each(SITES.map((site, index) => [index, site] as const))(
    'site %i is clear of the buildings, the lawn and the other sites',
    (index, { at }) => {
      const box = siteBox(at)
      expect(onPlate(box)).toBe(true)
      for (const other of [...blockBoxes, depotBox, lawnBox])
        expect(overlaps(box, other)).toBe(false)
      SITES.forEach((other, otherIndex) => {
        if (otherIndex !== index) expect(overlaps(box, siteBox(other.at))).toBe(false)
      })
    },
  )

  it.each(SITES.map((site, index) => [index, site] as const))(
    'the object at site %i shows from the camera',
    (_, { at }) => {
      for (const point of objectPoints(at)) expect(visible(point)).toBe(true)
    },
  )

  it.each(SITES.map((site, index) => [index, site] as const))(
    'the vehicle at the stop of site %i shows and leaves the object in sight',
    (_, { at, stop }) => {
      const [x, z] = stop.at
      const ahead: GroundPoint = [Math.sin(stop.heading), Math.cos(stop.heading)]
      for (const along of [-TRUCK.halfLength + 1, 0, TRUCK.halfLength - 1]) {
        expect(visible([x + ahead[0] * along, 1.5, z + ahead[1] * along])).toBe(true)
      }

      // In the truck's own frame, where it is an upright box along z.
      const local = ([px, py, pz]: Point): Point => {
        const dx = px - x
        const dz = pz - z
        return [dx * ahead[1] - dz * ahead[0], py, dx * ahead[0] + dz * ahead[1]]
      }
      const truck: Box = {
        min: [-TRUCK.halfWidth, 0, -TRUCK.halfLength],
        max: [TRUCK.halfWidth, TRUCK.height, TRUCK.halfLength],
      }
      const view = local([x + VIEW[0], VIEW[1], z + VIEW[2]])
      for (const point of objectPoints(at)) expect(hits(local(point), truck, view)).toBe(false)
    },
  )
})

describe('the buildings and the lawn', () => {
  const things = [...blockBoxes, depotBox, lawnBox]

  it('stand on the plate, clear of each other', () => {
    things.forEach((box, index) => {
      expect(onPlate(box)).toBe(true)
      things.forEach((other, otherIndex) => {
        if (otherIndex !== index) expect(overlaps(box, other)).toBe(false)
      })
    })
  })

  it('keep half a unit off the kerb', () => {
    for (const box of things) {
      for (const road of roads) {
        const [fromX, fromZ] = road.from
        const [toX, toZ] = road.to
        const reach = roadReach + 0.5
        const roadBox: Box = {
          min: [Math.min(fromX, toX) - reach, 0, Math.min(fromZ, toZ) - reach],
          max: [Math.max(fromX, toX) + reach, 1, Math.max(fromZ, toZ) + reach],
        }
        expect(overlaps(box, roadBox)).toBe(false)
      }
    }
  })

  it('put the scenery on the lawn', () => {
    for (const { at, crownRadius } of scenery) {
      expect(Math.abs(at[0] - lawn.x) + crownRadius).toBeLessThanOrEqual(lawn.width / 2)
      expect(Math.abs(at[1] - lawn.z) + crownRadius).toBeLessThanOrEqual(lawn.depth / 2)
    }
  })
})

const roadBoxOf = ({ from, to }: Road, reach: number): Box => ({
  min: [Math.min(from[0], to[0]) - reach, 0, Math.min(from[1], to[1]) - reach],
  max: [Math.max(from[0], to[0]) + reach, 1, Math.max(from[1], to[1]) + reach],
})

describe('the parking bays', () => {
  // The pad lies behind the bay point, as long as the vehicle along its heading.
  const padBox = ({ at: [x, z], heading }: PathPoint) => {
    const across = Math.abs(Math.sin(heading)) > 0.5
    return footprint(
      x - Math.sin(heading) * bayPad.offset,
      z - Math.cos(heading) * bayPad.offset,
      across ? bayPad.length : bayPad.width,
      across ? bayPad.width : bayPad.length,
      1,
    )
  }
  const bayBoxes = parkingBays.map(padBox)

  it('are six, the first three where they always were', () => {
    expect(parkingBays).toHaveLength(6)
    expect(parkingBays.slice(0, 3)).toEqual(
      [-28.5, -33.5, -38.5].map((z) => ({ at: [8.6, z], heading: -Math.PI / 2 })),
    )
  })

  it('face the depot road', () => {
    for (const { at, heading } of parkingBays) {
      expect(Math.abs(Math.sin(heading))).toBeCloseTo(1)
      expect(Math.sin(heading) * at[0]).toBeLessThan(0)
    }
  })

  it('lie on the plate, clear of each other, the buildings, the lawn and the roads', () => {
    bayBoxes.forEach((box, index) => {
      expect(onPlate(box)).toBe(true)
      for (const thing of [...blockBoxes, depotBox, lawnBox])
        expect(overlaps(box, thing)).toBe(false)
      bayBoxes.forEach((other, otherIndex) => {
        if (otherIndex !== index) expect(overlaps(box, other)).toBe(false)
      })
      for (const road of roads) expect(overlaps(box, roadBoxOf(road, roadReach))).toBe(false)
    })
  })

  it('show the vehicle parked in each of them', () => {
    for (const {
      at: [x, z],
    } of parkingBays) {
      expect(visible([x, TRUCK.height, z])).toBe(true)
      expect(visible([x, TRUCK.height / 2, z])).toBe(true)
    }
  })
})

const plotBoxes = PLOTS.map(({ at: [x, z], width, depth }) => footprint(x, z, width, depth, 1))

describe('the plots', () => {
  it('are the lawn in the ring first, then three blocks', () => {
    expect(PLOTS).toHaveLength(4)
    expect(PLOTS[0]).toMatchObject({ at: [lawn.x, lawn.z], width: lawn.width, depth: lawn.depth })
    for (const { at, width, depth } of PLOTS.slice(1)) {
      expect(blocks).toContainEqual(expect.objectContaining({ x: at[0], z: at[1], width, depth }))
    }
  })

  it('stay on the plate, clear of the roads and of each other', () => {
    plotBoxes.forEach((box, index) => {
      expect(onPlate(box)).toBe(true)
      for (const road of roads) expect(overlaps(box, roadBoxOf(road, roadReach))).toBe(false)
      plotBoxes.forEach((other, otherIndex) => {
        if (otherIndex !== index) expect(overlaps(box, other)).toBe(false)
      })
    })
  })

  // What stands on a plot today gives way to the module that takes it.
  it.each(PLOTS.map((plot, index) => [index, plot] as const))(
    'plot %i shows from the camera',
    (index, { at: [x, z], width, depth }) => {
      const others = occluders.filter((box) => !overlaps(box, plotBoxes[index]))
      const inset = 0.5
      const points: Point[] = [
        [x, 0.2, z],
        [x, 3, z],
        ...[-1, 1].flatMap((sx) =>
          [-1, 1].map((sz): Point => [
            x + sx * (width / 2 - inset),
            0.2,
            z + sz * (depth / 2 - inset),
          ]),
        ),
      ]
      for (const point of points) expect(others.every((box) => !hits(point, box))).toBe(true)
    },
  )

  it.each(PLOTS.map((plot, index) => [index, plot] as const))(
    'plot %i has its stop on the tour, level with it, in sight',
    (_, { at, width, depth, stop }) => {
      const pose = vehiclePose(tourPath, fractionNear(tourPath, stop.at), WHEELBASE)
      expect(pose.at[0]).toBeCloseTo(stop.at[0])
      expect(pose.at[1]).toBeCloseTo(stop.at[1])
      expect(pose.heading).toBeCloseTo(stop.heading)
      expect(distanceToPath(stop.at)).toBeLessThan(0.3)
      const alongX = Math.abs(Math.sin(stop.heading)) > 0.9
      const [axis, extent] = alongX ? [0, width] : [1, depth]
      expect(Math.abs(stop.at[axis] - at[axis])).toBeLessThanOrEqual(extent / 2)
      const [x, z] = stop.at
      expect(visible([x, 1.5, z])).toBe(true)
      expect(visible([x, TRUCK.height, z])).toBe(true)
    },
  )
})

// Room a post needs: thin, and as high as a site's object.
const POST_HALF = 0.3
const postBox = ([x, z]: GroundPoint) => footprint(x, z, POST_HALF * 2, POST_HALF * 2, 1)

describe('the posts', () => {
  it('are there', () => {
    expect(POSTS.length).toBeGreaterThanOrEqual(8)
  })

  it('come in the order the tour passes them', () => {
    const fractions = POSTS.map((post) => fractionNear(tourPath, post))
    expect(fractions).toEqual([...fractions].sort((a, b) => a - b))
  })

  it('stand evenly spaced, none crowding another', () => {
    POSTS.forEach((post, index) => {
      const distances = POSTS.filter((_, other) => other !== index).map((other) =>
        Math.hypot(other[0] - post[0], other[1] - post[1]),
      )
      expect(distances.some((distance) => Math.abs(distance - POST_SPACING) < 1e-9)).toBe(true)
      expect(Math.min(...distances)).toBeGreaterThanOrEqual(POST_SPACING / 2)
    })
  })

  it.each(POSTS.map((post, index) => [index, post] as const))(
    'post %i stands along the tour on the side away from the camera',
    (_, post) => {
      const nearest = pointAlong(tourPath, fractionNear(tourPath, post)).at
      expect(distanceToPath(post)).toBeLessThan(6)
      expect(post[0] - nearest[0] + (post[1] - nearest[1])).toBeLessThan(0)
    },
  )

  it.each(POSTS.map((post, index) => [index, post] as const))(
    'post %i is off the roads, the buildings and the plots, and clear of every site',
    (_, post) => {
      const box = postBox(post)
      expect(onPlate(box)).toBe(true)
      for (const road of roads) expect(overlaps(box, roadBoxOf(road, roadReach))).toBe(false)
      for (const other of [...blockBoxes, depotBox, ...plotBoxes])
        expect(overlaps(box, other)).toBe(false)
      for (const { at } of SITES) {
        expect(Math.hypot(at[0] - post[0], at[1] - post[1])).toBeGreaterThanOrEqual(2)
      }
    },
  )

  it.each(POSTS.map((post, index) => [index, post] as const))(
    'post %i shows from the camera',
    (_, [x, z]) => {
      for (const y of [0.2, OBJECT_HEIGHT / 2, OBJECT_HEIGHT]) expect(visible([x, y, z])).toBe(true)
    },
  )
})

describe('the places', () => {
  it('put the gateway on a flat roof', () => {
    const [x, y, z] = gatewayAt
    const roof = blocks.find(
      (block) =>
        block.roof === 'flat' &&
        Math.abs(x - block.x) < block.width / 2 &&
        Math.abs(z - block.z) < block.depth / 2,
    )
    expect(roof?.height).toBe(y)
  })

  it('make the town hall one of the blocks', () => {
    expect(blocks.some((block) => block.x === hallAt[0] && block.z === hallAt[1])).toBe(true)
  })

  it('look at what they show', () => {
    const near = (shot: { at: Point }, [x, z]: GroundPoint) =>
      Math.hypot(shot.at[0] - x, shot.at[2] - z)
    expect(shots.town.zoom).toBe(1)
    expect(near(shots.depot, depotAt)).toBeLessThan(4)
    expect(near(shots.vehicles, tourPath[0])).toBeLessThan(8)
    expect(near(shots.gateway, [gatewayAt[0], gatewayAt[2]])).toBeLessThan(4)
    expect(near(shots.hall, hallAt)).toBeLessThan(4)
    for (const shot of [shots.depot, shots.vehicles, shots.gateway, shots.hall]) {
      expect(shot.zoom).toBeGreaterThan(1)
    }
  })
})

describe('the overview', () => {
  const plateCorners: Point[] = [-plate.half, plate.half].flatMap((x) =>
    [-plate.half, plate.half].flatMap((z) => [
      [x, 0, z] as Point,
      [x, -plate.thickness, z] as Point,
    ]),
  )
  const roofCorners: Point[] = blocks.flatMap(({ x, z, width, depth, height, roofHeight }) =>
    [-1, 1].flatMap((sx) =>
      [-1, 1].map((sz): Point => [x + (sx * width) / 2, height + roofHeight, z + (sz * depth) / 2]),
    ),
  )

  it.each([
    ['tall stage beside the checklist', 700, 1400],
    ['wide stage of the finale', 1300, 975],
    ['phone stage', 390, 292],
  ])('frames the whole plate with a margin on a %s', (_, width, height) => {
    const zoom = overviewZoom(width, height, townBox)
    const centre = screenBox([shots.town.at])
    for (const point of [...plateCorners, ...roofCorners]) {
      const { left, top } = screenBox([point])
      expect(Math.abs((left - centre.left) * zoom)).toBeLessThanOrEqual(
        width / 2 - OVERVIEW_MARGIN + 1e-6,
      )
      expect(Math.abs((top - centre.top) * zoom)).toBeLessThanOrEqual(
        height / 2 - OVERVIEW_MARGIN + 1e-6,
      )
    }
  })

  it('looks at the middle of the plate on screen', () => {
    const plateBox = screenBox(plateCorners)
    const centre = screenBox([shots.town.at])
    expect(centre.left).toBeCloseTo((plateBox.left + plateBox.right) / 2)
    expect(Math.abs(centre.top - (plateBox.bottom + plateBox.top) / 2)).toBeLessThan(1)
  })
})
