import { PIN_POST } from '@green-ecolution/module-kit/components/town/pinSize'
import type { GroundPoint } from '@green-ecolution/module-kit/components/town/path'

export const binColors = {
  body: '#3D5F35',
  lid: '#34522D',
  sensor: '#2B2E2B',
} as const

/**
 * The landing page's bin, enlarged to read at the town's overview zoom. The
 * heap, the sensor and the pin are measured from it, so this one factor sizes
 * them all. At 1.5 the scraps by a bin stop just short of the carriageway: a
 * site stands 5 off the road's middle, and the carriageway is 2.5 wide each side.
 */
export const BIN_SCALE = 1.5

export const bin = {
  radius: 0.8 * BIN_SCALE,
  height: 2.1 * BIN_SCALE,
  lidRadius: 0.92 * BIN_SCALE,
  lidHeight: 0.16 * BIN_SCALE,
} as const

const clamp01 = (value: number) => Math.min(1, Math.max(0, value))

// Each site starts a little after the one before, and every one takes the same share to grow.
const GROW_SHARE = 0.5

/** How far the bin at `index` has come up while the module's objects come up as `grown`. */
export function siteGrowth(grown: number, index: number, count: number): number {
  if (count <= 1) return clamp01(grown)
  const start = (index / (count - 1)) * (1 - GROW_SHARE)
  return clamp01((grown - start) / GROW_SHARE)
}

/** On the wall of the first bin that faces the camera, under the lid. */
const SENSOR_REACH = bin.radius * Math.SQRT1_2
export const sensorOffset: GroundPoint = [SENSOR_REACH, SENSOR_REACH]
export const SENSOR_HEIGHT = bin.height - 0.45 * BIN_SCALE

export const pinHeight = (heapTop: number) => heapTop + PIN_POST + 0.2
