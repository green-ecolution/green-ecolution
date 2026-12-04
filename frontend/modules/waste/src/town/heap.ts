import { bin } from './bins'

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

// Relative to the foot of the bin: a heap on the lid and a little on the pavement.
export const rubbish: readonly Rubbish[] = [
  { at: [0, bin.height + 0.5, 0], radius: 0.85, color: rubbishColors.paper },
  { at: [0.45, bin.height + 1, -0.25], radius: 0.6, color: rubbishColors.grey },
  { at: [-0.4, bin.height + 0.9, 0.35], radius: 0.55, color: rubbishColors.card },
  { at: [0.15, bin.height + 1.35, 0.1], radius: 0.45, color: rubbishColors.white },
  { at: [1.1, 0.3, 0.55], radius: 0.36, color: rubbishColors.card },
  { at: [-0.4, 0.25, 1.2], radius: 0.3, color: rubbishColors.grey },
  { at: [0.7, 0.22, 1.1], radius: 0.25, color: rubbishColors.paper },
]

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
