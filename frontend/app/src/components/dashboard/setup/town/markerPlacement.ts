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

const onStage = (x: number, stageWidth: number) =>
  x >= MARKER_SIZE / 2 && x <= stageWidth - MARKER_SIZE / 2

// The order a marker at its own spot tries the steps in: right before left, one before two.
const rank = (step: number) => 2 * Math.abs(step) - 2 + (step < 0 ? 1 : 0)

function fits(
  spots: readonly ScreenSpot[],
  index: number,
  step: number,
  stageWidth: number,
  reach: number,
): boolean {
  if (step === 0 || Math.abs(step) > reach) return false
  const [x, y] = spots[index]
  const candidate = x + step * MARKER_STEP
  return onStage(candidate, stageWidth) && !coversAny(spots, index, candidate, y)
}

// The free step nearest `kept`, of two equally near the one nearer the marker's own spot; 0 if none.
function freeStep(
  spots: readonly ScreenSpot[],
  index: number,
  kept: number,
  stageWidth: number,
  reach: number,
): number {
  for (let distance = 0; distance <= reach + Math.abs(kept); distance++) {
    const up = kept + distance
    const down = kept - distance
    const first = rank(down) < rank(up) ? down : up
    const second = first === up ? down : up
    if (fits(spots, index, first, stageWidth, reach)) return first
    if (distance > 0 && fits(spots, index, second, stageWidth, reach)) return second
  }
  return 0
}

/**
 * Moves each of the first `count` spots that would cover an earlier one aside, a step to the
 * right, then to the left, then two, so the earlier marker keeps its place and the later one
 * stays as near its own as the crowd allows. A marker never leaves the stage for it; with no
 * free spot left on the stage it keeps its own. Works in place and allocates nothing: it runs
 * every frame.
 *
 * `sides` carries each marker's offset in steps from frame to frame. A moved marker searches
 * from the side it holds, so it stays there while that is free and otherwise takes the free
 * spot nearest it; searching from its own spot instead makes it hop across as the camera glides.
 */
export function spreadMarkers(
  spots: ScreenSpot[],
  count: number,
  stageWidth: number,
  sides: number[] = [],
) {
  const limit = Math.min(count, spots.length)
  for (let index = 0; index < limit; index++) {
    const spot = spots[index]
    const side = coversAny(spots, index, spot[0], spot[1])
      ? freeStep(spots, index, sides[index] ?? 0, stageWidth, limit)
      : 0
    spot[0] += side * MARKER_STEP
    sides[index] = side
  }
}
