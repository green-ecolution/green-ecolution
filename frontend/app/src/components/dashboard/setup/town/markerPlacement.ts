/** Moves a scene marker onto its point of the stage; only a placed marker can be seen, focused or read out. */
export function placeMarker(node: HTMLElement, left: number, top: number) {
  node.style.transform = `translate(${left.toFixed(1)}px, ${top.toFixed(1)}px) translate(-50%, -100%)`
  node.style.visibility = 'visible'
  node.dataset.placed = 'true'
}

export type ScreenSpot = [number, number]

/** Pixels a marker's button takes on the stage (`min-h-11 min-w-11`). */
export const MARKER_SIZE = 44
export const MARKER_STEP = MARKER_SIZE

const coversAny = (spots: readonly ScreenSpot[], before: number, x: number, y: number) => {
  for (let index = 0; index < before; index++) {
    const [ox, oy] = spots[index]
    if (Math.abs(x - ox) < MARKER_SIZE && Math.abs(y - oy) < MARKER_SIZE) return true
  }
  return false
}

/**
 * Moves each of the first `count` spots that would cover an earlier one aside, a step to the
 * right, then to the left, then two, so the earlier marker keeps its place and the later one
 * stays as near its own as the crowd allows. Works in place: it runs every frame.
 */
export function spreadMarkers(spots: ScreenSpot[], count: number) {
  const limit = Math.min(count, spots.length)
  for (let index = 1; index < limit; index++) {
    const spot = spots[index]
    const [x, y] = spot
    for (let attempt = 0; attempt <= 2 * limit; attempt++) {
      const steps = Math.ceil(attempt / 2) * (attempt % 2 === 0 ? -1 : 1)
      if (!coversAny(spots, index, x + steps * MARKER_STEP, y)) {
        spot[0] = x + steps * MARKER_STEP
        break
      }
    }
  }
}
