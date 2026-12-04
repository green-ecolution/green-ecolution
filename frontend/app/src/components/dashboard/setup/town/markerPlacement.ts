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

const covers = (a: ScreenSpot, b: ScreenSpot) =>
  Math.abs(a[0] - b[0]) < MARKER_SIZE && Math.abs(a[1] - b[1]) < MARKER_SIZE

/**
 * Moves each of the first `count` spots that would cover an earlier one aside, a step at a
 * time, so the earlier marker keeps its place. Works in place: it runs every frame.
 */
export function spreadMarkers(spots: ScreenSpot[], count: number) {
  const limit = Math.min(count, spots.length)
  for (let index = 1; index < limit; index++) {
    const spot = spots[index]
    for (let tries = 0; tries < limit; tries++) {
      let covered = false
      for (let before = 0; before < index; before++) {
        if (covers(spot, spots[before])) covered = true
      }
      if (!covered) break
      spot[0] += MARKER_STEP
    }
  }
}
