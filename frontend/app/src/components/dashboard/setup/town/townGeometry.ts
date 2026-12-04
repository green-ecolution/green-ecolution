import { BufferGeometry, CylinderGeometry, ExtrudeGeometry, Matrix4, Shape } from 'three'
import {
  merged,
  painted,
  placed,
  roundedSlab,
  unitBox,
  unitCylinder,
  unitDisc,
  unitLobe,
} from '@green-ecolution/module-kit/components/town/geometry'
import { blockTones, townColors } from '@green-ecolution/module-kit/components/town/palette'
import type { GroundPoint } from '@green-ecolution/module-kit/components/town/path'
import type { TownPlot } from '@green-ecolution/module-kit/components/town/types'
import type { TownDressing } from './dressing'
import {
  centerLine,
  depotAt,
  depotBuilding,
  kerb,
  lawn,
  lawnHeight,
  bayPad,
  PAINTED_BAYS,
  parkingBays,
  plate,
  roadHeight,
  roads,
  roadWidth,
  type CityBlock,
  type Road,
  type Scenery,
} from './townPlan'

const windowSpec = {
  width: 1.1,
  height: 1.3,
  /** Wall left between two windows and at either end of a row. */
  gap: 0.9,
  /** Wall below a window in its storey. */
  sill: 0.6,
  /** How far the frame stands proud of the wall. */
  relief: 0.08,
} as const
const parapet = { height: 0.3, width: 0.35 } as const
const doorSpec = { width: 1.4, height: 2.1 } as const
const ROOF_SLAB = 0.22
const ROOF_OVERHANG = 0.35

const baysFor = (faceLength: number) =>
  Math.max(0, Math.floor((faceLength - windowSpec.gap) / (windowSpec.width + windowSpec.gap)))

/** Kerb, carriageway and centre line of a road that runs along x or along z. */
function roadGeometry(road: Road): BufferGeometry[] {
  const [fromX, fromZ] = road.from
  const [toX, toZ] = road.to
  const alongX = fromZ === toZ
  const length = alongX ? Math.abs(toX - fromX) : Math.abs(toZ - fromZ)
  const x = (fromX + toX) / 2
  const z = (fromZ + toZ) / 2
  const box = (width: number, height: number): [number, number, number] =>
    alongX ? [length, height, width] : [width, height, length]
  const kerbTop = roadHeight - kerb.drop

  const pattern = centerLine.dash + centerLine.gap
  const dashes = Array.from({ length: Math.floor(length / pattern) }, (_, index) => {
    const along = -length / 2 + centerLine.gap / 2 + index * pattern + centerLine.dash / 2
    return painted(
      unitBox,
      placed(
        alongX
          ? [x + along, roadHeight + centerLine.lift, z]
          : [x, roadHeight + centerLine.lift, z + along],
        alongX
          ? [centerLine.dash, 0.02, centerLine.width]
          : [centerLine.width, 0.02, centerLine.dash],
      ),
      townColors.roadLine,
    )
  })

  return [
    painted(
      unitBox,
      placed([x, kerbTop / 2, z], box(roadWidth + kerb.width * 2, kerbTop)),
      townColors.kerb,
    ),
    painted(unitBox, placed([x, roadHeight / 2, z], box(roadWidth, roadHeight)), townColors.road),
    ...dashes,
  ]
}

/**
 * Two slabs leaning against each other over the ridge, with the gable ends
 * left open for the wall colour underneath to show.
 */
function gableRoof(
  at: readonly [number, number, number],
  span: number,
  length: number,
  rise: number,
  alongX: boolean,
  color: string,
): BufferGeometry[] {
  const half = span / 2
  const pitch = Math.atan2(rise, half)
  const slope = Math.hypot(half, rise) + ROOF_OVERHANG
  const turn = alongX ? new Matrix4().makeRotationY(Math.PI / 2) : new Matrix4()

  return [1, -1].map((side) =>
    painted(
      unitBox,
      new Matrix4()
        .makeTranslation(...at)
        .multiply(turn)
        .multiply(new Matrix4().makeTranslation(0, rise, 0))
        .multiply(new Matrix4().makeRotationZ(side * pitch))
        // lifted a hair off the gable prism underneath so the two never z-fight
        .multiply(new Matrix4().makeTranslation((side * -slope) / 2, ROOF_SLAB / 2 + 0.03, 0))
        .multiply(new Matrix4().makeScale(slope, ROOF_SLAB, length + ROOF_OVERHANG * 2)),
      color,
    ),
  )
}

/** The triangular wall piece under a gable roof, standing on the eaves line. */
function gableEnds(
  at: readonly [number, number, number],
  span: number,
  length: number,
  rise: number,
  alongX: boolean,
  color: string,
): BufferGeometry {
  const shape = new Shape()
  shape.moveTo(-span / 2, 0)
  shape.lineTo(span / 2, 0)
  shape.lineTo(0, rise)
  shape.closePath()

  const prism = new ExtrudeGeometry(shape, { depth: length, bevelEnabled: false })
  prism.translate(0, 0, -length / 2)
  const turn = alongX ? new Matrix4().makeRotationY(Math.PI / 2) : new Matrix4()
  return painted(prism, new Matrix4().makeTranslation(...at).multiply(turn), color)
}

/** Windows a little proud of the two walls the camera sees, one row per storey. */
function facadeOpenings(block: CityBlock): BufferGeometry[] {
  const parts: BufferGeometry[] = []
  const storey = block.height / block.floors
  const { width, height, gap, relief } = windowSpec

  for (const face of ['+x', '+z'] as const) {
    const alongZ = face === '+x'
    const faceLength = alongZ ? block.depth : block.width
    const out = (alongZ ? block.width : block.depth) / 2 + relief / 2
    const opening = (along: number, y: number, tall: number, wide: number, color: string) =>
      painted(
        unitBox,
        alongZ
          ? placed([block.x + out, y, block.z + along], [relief, tall, wide])
          : placed([block.x + along, y, block.z + out], [wide, tall, relief]),
        color,
      )

    const bays = baysFor(faceLength)
    const row = bays * width + (bays - 1) * gap
    const hasDoor = block.door === face
    const doorClearance = (doorSpec.width + width) / 2 + 0.2

    for (let floor = 0; floor < block.floors; floor++) {
      const y = floor * storey + windowSpec.sill + height / 2
      for (let bay = 0; bay < bays; bay++) {
        const along = -row / 2 + width / 2 + bay * (width + gap)
        if (hasDoor && floor === 0 && Math.abs(along) < doorClearance) continue
        parts.push(opening(along, y, height, width, townColors.window))
      }
    }

    if (hasDoor) {
      parts.push(opening(0, doorSpec.height / 2, doorSpec.height, doorSpec.width, townColors.door))
    }
  }

  return parts
}

function flatRoof(block: CityBlock): BufferGeometry[] {
  const top = block.height
  const inner = parapet.width
  return [
    painted(
      unitBox,
      placed([block.x, top + 0.04, block.z], [block.width - inner, 0.08, block.depth - inner]),
      townColors.blockRoof,
    ),
    ...[1, -1].map((side) =>
      painted(
        unitBox,
        placed(
          [block.x + (side * (block.width - inner)) / 2, top + parapet.height / 2, block.z],
          [inner, parapet.height, block.depth],
        ),
        townColors.blockShaded,
      ),
    ),
    ...[1, -1].map((side) =>
      painted(
        unitBox,
        placed(
          [block.x, top + parapet.height / 2, block.z + (side * (block.depth - inner)) / 2],
          [block.width, parapet.height, inner],
        ),
        townColors.blockShaded,
      ),
    ),
  ]
}

function blockGeometry(block: CityBlock): BufferGeometry[] {
  const tone = blockTones[block.tone]
  const parts = [
    painted(
      unitBox,
      placed([block.x, block.height / 2, block.z], [block.width, block.height, block.depth]),
      tone,
    ),
    ...facadeOpenings(block),
  ]

  if (block.roof === 'flat') return [...parts, ...flatRoof(block)]

  const alongX = block.width >= block.depth
  const span = alongX ? block.depth : block.width
  const length = alongX ? block.width : block.depth
  const eaves = [block.x, block.height, block.z] as const
  return [
    ...parts,
    gableEnds(eaves, span, length, block.roofHeight, alongX, tone),
    ...gableRoof(eaves, span, length, block.roofHeight, alongX, townColors.blockGableRoof),
  ]
}

// A crown of four lobes around the body, mirrored on every other plant so a
// row of them does not read as copies.
const lobes: readonly { at: readonly [number, number, number]; radius: number }[] = [
  { at: [0, 0, 0], radius: 1 },
  { at: [0.55, -0.2, 0.35], radius: 0.7 },
  { at: [-0.5, -0.15, -0.4], radius: 0.65 },
  { at: [0.1, 0.55, -0.15], radius: 0.6 },
]

const crownCentre = (plant: Scenery) => plant.trunkHeight + plant.crownRadius * 0.65

function sceneryGeometry(plant: Scenery, index: number): BufferGeometry[] {
  const [x, z] = plant.at
  const crown = plant.crownRadius
  const mirror = index % 2 === 0 ? 1 : -1
  const lit = plant.dark ? townColors.canopyDark : townColors.canopyLit
  const body = plant.dark ? townColors.canopyDeep : townColors.canopy

  return [
    painted(
      new CylinderGeometry(0.24, 0.34, 1, 8),
      placed([x, plant.trunkHeight / 2, z], [1, plant.trunkHeight, 1]),
      townColors.trunk,
    ),
    ...lobes.map((lobe, lobeIndex) =>
      painted(
        unitLobe,
        placed(
          [
            x + lobe.at[0] * crown * mirror,
            crownCentre(plant) + lobe.at[1] * crown,
            z + lobe.at[2] * crown,
          ],
          [lobe.radius * crown, lobe.radius * crown, lobe.radius * crown],
        ),
        lobeIndex === 0 ? body : lit,
      ),
    ),
  ]
}

// A pale pad under each bay, so a waiting vehicle stands on its own place.
const bayGeometry = ({ at: [x, z] }: (typeof parkingBays)[number]): BufferGeometry =>
  painted(
    unitBox,
    placed([x + bayPad.offset, 0.03, z], [bayPad.length, 0.06, bayPad.width]),
    townColors.unitTop,
  )

const side = plate.half * 2

export const groundGeometry = roundedSlab(side, side, plate.radius, plate.thickness).translate(
  0,
  -plate.thickness,
  0,
)

/** A claimed plot is paved like a bay, inside a rim of what lies around it. */
const pad = { inset: 0.8, radius: 0.8, height: lawnHeight + 0.04 } as const

const padGeometry = ({ at: [x, z], width, depth }: TownPlot): BufferGeometry =>
  painted(
    roundedSlab(width - pad.inset * 2, depth - pad.inset * 2, pad.radius, pad.height),
    new Matrix4().makeTranslation(x, 0, z),
    townColors.unitTop,
  )

const shadowOf = (plant: Scenery) => {
  const radius = plant.crownRadius * 0.95
  return unitDisc
    .clone()
    .applyMatrix4(
      placed(
        [plant.at[0] + radius * 0.25, lawnHeight + 0.02, plant.at[1] + radius * 0.2],
        [radius, 1, radius],
      ),
    )
}

export interface DressedGeometry {
  town: BufferGeometry
  shadow: BufferGeometry
}

// The plots are fixed, so few dressings ever exist; each is built once and kept, like the town always was.
const dressed = new Map<string, DressedGeometry>()

/** Nothing in here ever moves, so it is one geometry and one draw call. */
export function dressedGeometry({ blocks, scenery, pads }: TownDressing): DressedGeometry {
  const key = pads.map(({ at }) => at.join()).join(';')
  const known = dressed.get(key)
  if (known) return known
  const built = {
    town: merged([
      ...roads.flatMap(roadGeometry),
      ...blocks.flatMap(blockGeometry),
      painted(
        roundedSlab(lawn.width, lawn.depth, 1.2, lawnHeight),
        new Matrix4().makeTranslation(lawn.x, 0, lawn.z),
        townColors.lawn,
      ),
      ...scenery.flatMap(sceneryGeometry),
      ...pads.map(padGeometry),
      ...parkingBays.slice(0, PAINTED_BAYS).map(bayGeometry),
    ]),
    // Nothing to merge once a claimed lawn has taken every plant.
    shadow: scenery.length > 0 ? merged(scenery.map(shadowOf)) : new BufferGeometry(),
  }
  dressed.set(key, built)
  return built
}

/** The depot hall with its gate towards the road and the refill post beside it; rises from y = 0. */
export const hallGeometry = (() => {
  const [x, z] = depotAt
  const { width, depth, height, roofHeight, door } = depotBuilding
  const eaves = [x, height, z] as const
  const relief = windowSpec.relief
  const post: GroundPoint = [x + width / 2 - 1.2, z + depth / 2 + 1.4]

  return merged([
    painted(unitBox, placed([x, height / 2, z], [width, height, depth]), townColors.depot),
    gableEnds(eaves, depth, width, roofHeight, true, townColors.depot),
    ...gableRoof(eaves, depth, width, roofHeight, true, townColors.depotRoof),
    painted(
      unitBox,
      placed([x + width / 2 + relief / 2, door.height / 2, z], [relief, door.height, door.width]),
      townColors.depotDoor,
    ),
    ...[0.25, 0.5, 0.75].map((share) =>
      painted(
        unitBox,
        placed([x + width / 2 + relief, door.height * share, z], [relief, 0.08, door.width]),
        townColors.depot,
      ),
    ),
    painted(unitBox, placed([post[0], 0.9, post[1]], [0.9, 1.8, 0.7]), townColors.refillCabinet),
    painted(unitBox, placed([post[0], 1.86, post[1]], [1, 0.12, 0.8]), townColors.refill),
    painted(
      unitCylinder,
      placed([post[0] + 0.7, 0.8, post[1]], [0.12, 1.6, 0.12]),
      townColors.refill,
    ),
  ])
})()

const cornerArm = 2.2
const cornerThickness = 0.35

/** L-shaped marks at the corners of a rectangle on the ground. */
function cornerMarks(x: number, z: number, halfWidth: number, halfDepth: number, y: number) {
  return merged(
    [1, -1].flatMap((sx) =>
      [1, -1].flatMap((sz) => {
        const cx = x + sx * halfWidth
        const cz = z + sz * halfDepth
        return [
          painted(
            unitBox,
            placed([cx - (sx * cornerArm) / 2, y, cz], [cornerArm, 0.1, cornerThickness]),
            townColors.stop,
          ),
          painted(
            unitBox,
            placed([cx, y, cz - (sz * cornerArm) / 2], [cornerThickness, 0.1, cornerArm]),
            townColors.stop,
          ),
        ]
      }),
    ),
  )
}

/** Corner marks of the depot plot while no station exists. */
export const plotMarksGeometry = cornerMarks(
  depotAt[0],
  depotAt[1],
  depotBuilding.width / 2 + 0.8,
  depotBuilding.depth / 2 + 0.8,
  0.05,
)

const padMarks = new Map<TownPlot, BufferGeometry>()

/** Corner marks on the pad of a claimed plot while its module's step is open. */
export function padMarksGeometry(plot: TownPlot): BufferGeometry {
  const known = padMarks.get(plot)
  if (known) return known
  const built = cornerMarks(
    plot.at[0],
    plot.at[1],
    plot.width / 2 - pad.inset,
    plot.depth / 2 - pad.inset,
    pad.height + 0.05,
  )
  padMarks.set(plot, built)
  return built
}
