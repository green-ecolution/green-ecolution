import type { PinTone } from '@green-ecolution/module-kit/components/town/palette'

// The bins module draws the bin at this scale and size; the heap is laid out around it.
const BIN_SCALE = 1.5
export const BIN_LID_RADIUS = 0.92 * BIN_SCALE

export interface Rubbish {
  at: readonly [number, number, number]
  radius: number
  color: string
}

const rubbishColors = {
  paper: '#C8BE9E',
  grey: '#8E8B7E',
  card: '#C08A50',
  white: '#E8E3D2',
} as const

// The landing page's heap at its bin's size, relative to the foot of the bin:
// on the lid and a little on the pavement.
const landingBinHeight = 2.1
const landingRubbish: readonly Rubbish[] = [
  { at: [0, landingBinHeight + 0.5, 0], radius: 0.85, color: rubbishColors.paper },
  { at: [0.45, landingBinHeight + 1, -0.25], radius: 0.6, color: rubbishColors.grey },
  { at: [-0.4, landingBinHeight + 0.9, 0.35], radius: 0.55, color: rubbishColors.card },
  { at: [0.15, landingBinHeight + 1.35, 0.1], radius: 0.45, color: rubbishColors.white },
  { at: [1.1, 0.3, 0.55], radius: 0.36, color: rubbishColors.card },
  { at: [-0.4, 0.25, 1.2], radius: 0.3, color: rubbishColors.grey },
  { at: [0.7, 0.22, 1.1], radius: 0.25, color: rubbishColors.paper },
]

export const rubbish: readonly Rubbish[] = landingRubbish.map(({ at, radius, color }) => ({
  at: [at[0] * BIN_SCALE, at[1] * BIN_SCALE, at[2] * BIN_SCALE],
  radius: radius * BIN_SCALE,
  color,
}))

export const HEAP_TOP = Math.max(...rubbish.map(({ at, radius }) => at[1] + radius))

const clamp01 = (value: number) => Math.min(1, Math.max(0, value))

// An emptied bin stays clear for the first half of the wait, so a running town reads as kept.
const CLEAR_UNTIL = 0.5

/**
 * How big the heap on a bin is: none until half the wait, then growing
 * smoothly to full when the bin is due; while it is served it shrinks to
 * nothing over the stop.
 */
export function heapLevel(due: number, work: number, serving: boolean): number {
  const t = clamp01((due - CLEAR_UNTIL) / (1 - CLEAR_UNTIL))
  const level = t * t * (3 - 2 * t)
  return serving ? level * (1 - clamp01(work)) : level
}

// Yellow from the first visible change, red once the object visibly turns, at `due` 0.70. The core
// guarantees no `due` at departure: with the two modules that exist it is at least 0.717 (only the
// second module's step done; 0.746 needs every step done), but with four or more kerb modules and
// open steps it falls below 0.70, so the light can then still be yellow when the vehicle leaves.
const TONE_WARN_FROM = 0.02
const TONE_ALERT_FROM = 0.35
// The core sets `due` to 0 from the first frame of a stop, so the light waits for the work itself.
const TONE_SERVED_AT = 0.6

/** The sensor's light: follows the heap; at a stop red until the work is mostly done. */
export function sensorTone(due: number, working: number | null): PinTone {
  if (working !== null) return working < TONE_SERVED_AT ? 'alert' : 'ok'
  const level = heapLevel(due, 0, false)
  if (level >= TONE_ALERT_FROM) return 'alert'
  return level >= TONE_WARN_FROM ? 'warn' : 'ok'
}
