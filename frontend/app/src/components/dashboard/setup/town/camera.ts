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
