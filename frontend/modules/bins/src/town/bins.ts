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
 * them all. At 1.5 the scraps by a bin stop just short of the carriageway,
 * which the core keeps `SITE_ROAD_CLEARANCE` away from every site.
 */
export const BIN_SCALE = 1.5

export const bin = {
  radius: 0.8 * BIN_SCALE,
  height: 2.1 * BIN_SCALE,
  lidRadius: 0.92 * BIN_SCALE,
  lidHeight: 0.16 * BIN_SCALE,
} as const

/** On the wall of the first bin that faces the camera, under the lid. */
const SENSOR_REACH = bin.radius * Math.SQRT1_2
export const sensorOffset: GroundPoint = [SENSOR_REACH, SENSOR_REACH]
export const SENSOR_HEIGHT = bin.height - 0.45 * BIN_SCALE

/** Where a heap a task piles on the bin ends; the pin stands above it. */
export const PILE_TOP = 3.9 * BIN_SCALE

export const pinHeight = (pileTop: number) => pileTop + PIN_POST + 0.2
