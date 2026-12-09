import { Color } from 'three'
import { townColors, type PinTone } from '@green-ecolution/module-kit/components/town/palette'

export const crownTones = {
  fresh: townColors.canopy,
  freshLit: townColors.canopyLit,
  dry: '#C9B86A',
  dryLit: '#D8C97F',
} as const

const fresh = new Color(crownTones.fresh)
const freshLit = new Color(crownTones.freshLit)
const dry = new Color(crownTones.dry)
const dryLit = new Color(crownTones.dryLit)

// A watered crown stays fresh for the first half of the wait, so a running town reads as alive.
const FRESH_UNTIL = 0.5

/** How dry a crown looks: 0 until half the wait, then rising smoothly to 1 when the site is due. */
export function crownDryness(due: number): number {
  const t = Math.min(1, Math.max(0, (due - FRESH_UNTIL) / (1 - FRESH_UNTIL)))
  return t * t * (3 - 2 * t)
}

/** Fresh at 0, right after the stop; dry at 1, when the site is due again. */
export function crownColor(due: number, lit = false, target = new Color()): Color {
  const share = crownDryness(due)
  return lit ? target.lerpColors(freshLit, dryLit, share) : target.lerpColors(fresh, dry, share)
}

// Yellow from the first visible change, red once the object visibly turns, at `due` 0.70. The core
// guarantees no `due` at departure: with the two modules that exist it is at least 0.717 (only the
// second module's step done; 0.746 needs every step done), but with four or more kerb modules and
// open steps it falls below 0.70, so the light can then still be yellow when the vehicle leaves.
const TONE_WARN_FROM = 0.02
const TONE_ALERT_FROM = 0.35
// The core sets `due` to 0 from the first frame of a stop, so the light waits for the work itself.
const TONE_SERVED_AT = 0.6

/** The sensor's light: follows the crown; at a stop red until the work is mostly done. */
export function sensorTone(due: number, working: number | null): PinTone {
  if (working !== null) return working < TONE_SERVED_AT ? 'alert' : 'ok'
  const level = crownDryness(due)
  if (level >= TONE_ALERT_FROM) return 'alert'
  return level >= TONE_WARN_FROM ? 'warn' : 'ok'
}
