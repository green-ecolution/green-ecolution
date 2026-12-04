/** Moves a scene marker onto its point of the stage; only a placed marker can be seen, focused or read out. */
export function placeMarker(node: HTMLElement, left: number, top: number) {
  node.style.transform = `translate(${left.toFixed(1)}px, ${top.toFixed(1)}px) translate(-50%, -100%)`
  node.style.visibility = 'visible'
  node.dataset.placed = 'true'
}

export type ScreenSpot = [number, number]

/** Pixels of a marker's disc (`size-8`); its button is larger only to be easy to hit. */
export const MARKER_SIZE = 32
export const MARKER_STEP = MARKER_SIZE + 4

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
 * stays as near its own as the crowd allows. A marker never leaves the stage for it; with no
 * free spot left on the stage it keeps its own. Works in place: it runs every frame.
 */
export function spreadMarkers(spots: ScreenSpot[], count: number, stageWidth: number) {
  const limit = Math.min(count, spots.length)
  const onStage = (x: number) => x >= MARKER_SIZE / 2 && x <= stageWidth - MARKER_SIZE / 2
  for (let index = 1; index < limit; index++) {
    const spot = spots[index]
    const [x, y] = spot
    for (let attempt = 0; attempt <= 2 * limit; attempt++) {
      const candidate = x + Math.ceil(attempt / 2) * (attempt % 2 === 0 ? -1 : 1) * MARKER_STEP
      if (attempt > 0 && !onStage(candidate)) continue
      if (!coversAny(spots, index, candidate, y)) {
        spot[0] = candidate
        break
      }
    }
  }
}
