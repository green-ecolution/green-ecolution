import { Color } from 'three'
import { townColors } from '@green-ecolution/module-kit/components/town/palette'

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

/** Fresh at 0, right after the stop; dry at 1, when the site is due again. */
export function crownColor(due: number, lit = false, target = new Color()): Color {
  const share = Math.min(1, Math.max(0, due))
  return lit ? target.lerpColors(freshLit, dryLit, share) : target.lerpColors(fresh, dry, share)
}
