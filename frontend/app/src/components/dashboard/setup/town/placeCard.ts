import type { ScreenPoint } from './buildTown'

export const CARD_WIDTH = 260
const MARGIN = 12
/** The marker button stands 44 px tall on its anchor. */
const ABOVE_MARKER = 44 + 8
const BELOW_MARKER = 14

export type CardPlacement = { left: number } & ({ top: number } | { bottom: number })

/**
 * Puts the card on the side of the marker with more room. Above, it hangs from `bottom`,
 * so its own height, which depends on how the text wraps, never pushes it onto the marker.
 */
export function placeCard(
  [x, y]: ScreenPoint,
  stage: { width: number; height: number },
  cardWidth = CARD_WIDTH,
): CardPlacement {
  const left = Math.max(MARGIN, Math.min(stage.width - cardWidth - MARGIN, x - cardWidth / 2))
  const roomAbove = y - ABOVE_MARKER
  const roomBelow = stage.height - y - BELOW_MARKER
  return roomAbove >= roomBelow
    ? { left, bottom: stage.height - roomAbove }
    : { left, top: y + BELOW_MARKER }
}
