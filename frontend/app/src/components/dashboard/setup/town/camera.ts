export interface Shot {
  /** The point the camera looks at. */
  at: readonly [number, number, number]
  /** Enlargement against the shot that shows the whole town. */
  zoom: number
}

export const HOVER_ZOOM = 2.2
export const WORK_ZOOM = 1.6

export interface CameraInput {
  /** A running celebration or announcement, which keeps the camera on its step. */
  celebrating: Shot | null
  finale: boolean
  /** The step hovered or focused in the list or the town. */
  hovered: Shot | null
  /** The stop a vehicle works at right now. */
  working: Shot | null
  pointerInside: boolean
  reduced: boolean
}

/** Under reduced motion the camera cuts to its goal instead of travelling there. */
export function cameraGoal(input: CameraInput, town: Shot): { shot: Shot; cut: boolean } {
  const cut = input.reduced
  if (input.celebrating) return { shot: input.celebrating, cut }
  if (input.finale) return { shot: town, cut }
  if (input.hovered) return { shot: input.hovered, cut }
  if (input.working && !input.pointerInside && !input.reduced) return { shot: input.working, cut }
  return { shot: town, cut }
}

export type WorldPoint = readonly [number, number, number]

// The camera always looks down along -(1, 1, 1) with y up, so these are its screen axes.
const ACROSS: WorldPoint = [Math.SQRT1_2, 0, -Math.SQRT1_2]
const UP: WorldPoint = [-1 / Math.sqrt(6), 2 / Math.sqrt(6), -1 / Math.sqrt(6)]

const along = (point: WorldPoint, axis: WorldPoint) =>
  point[0] * axis[0] + point[1] * axis[1] + point[2] * axis[2]

/** Where points lie on screen, in world units across and up. */
export interface ScreenBox {
  left: number
  right: number
  bottom: number
  top: number
}

export function screenBox(points: readonly WorldPoint[]): ScreenBox {
  const across = points.map((point) => along(point, ACROSS))
  const up = points.map((point) => along(point, UP))
  return {
    left: Math.min(...across),
    right: Math.max(...across),
    bottom: Math.min(...up),
    top: Math.max(...up),
  }
}

/** A point to look at that puts the middle of the box in the middle of the stage. */
export function boxCentre({ left, right, bottom, top }: ScreenBox): WorldPoint {
  const x = (left + right) / 2
  const y = (bottom + top) / 2
  return [ACROSS[0] * x + UP[0] * y, ACROSS[1] * x + UP[1] * y, ACROSS[2] * x + UP[2] * y]
}

/** Css pixels left free on each side of the overview. */
export const OVERVIEW_MARGIN = 16

/**
 * Css pixels per world unit, the orthographic zoom, that fit the box with its margin into a
 * stage of that size; every other shot enlarges this one.
 */
export function overviewZoom(width: number, height: number, box: ScreenBox): number {
  const fit = Math.min(
    (width - 2 * OVERVIEW_MARGIN) / (box.right - box.left),
    (height - 2 * OVERVIEW_MARGIN) / (box.top - box.bottom),
  )
  // A stage not laid out yet must not turn the projection inside out.
  return Math.max(fit, 0.01)
}
