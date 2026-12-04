import { PIN_POST } from '@green-ecolution/module-kit/components/town/pinSize'
import type { GroundPoint } from '@green-ecolution/module-kit/components/town/path'

export const binColors = {
  body: '#3D5F35',
  lid: '#34522D',
  sensor: '#2B2E2B',
} as const

// Larger than life, so it still reads as a bin on a small stage.
export const bin = {
  radius: 0.8,
  height: 2.1,
  lidRadius: 0.92,
  lidHeight: 0.16,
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
export const SENSOR_HEIGHT = bin.height - 0.45

export const pinHeight = (heapTop: number) => heapTop + PIN_POST + 0.2
