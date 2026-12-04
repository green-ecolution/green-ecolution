import { describe, expect, it } from 'vitest'
import { cameraGoal, type CameraInput } from './camera'
import type { Shot } from './townPlan'

const town: Shot = { at: [0, 1, 0], zoom: 1 }
const party: Shot = { at: [1, 1, 1], zoom: 2 }
const hover: Shot = { at: [2, 1, 2], zoom: 2.2 }
const work: Shot = { at: [3, 1, 3], zoom: 1.6 }

const calm: CameraInput = {
  celebrating: null,
  finale: false,
  hovered: null,
  working: null,
  pointerInside: false,
  reduced: false,
}

const goal = (input: Partial<CameraInput>) => cameraGoal({ ...calm, ...input }, town)

describe('cameraGoal', () => {
  it('shows the town when nothing goes on', () => {
    expect(goal({})).toEqual({ shot: town, cut: false })
  })

  it('stays on a celebration above everything else', () => {
    expect(goal({ celebrating: party, finale: true, hovered: hover, working: work }).shot).toBe(
      party,
    )
  })

  it('shows the whole town for the finale', () => {
    expect(goal({ finale: true, hovered: hover, working: work }).shot).toBe(town)
  })

  it('goes to the hovered step before the work', () => {
    expect(goal({ hovered: hover, working: work }).shot).toBe(hover)
    expect(goal({ hovered: hover, pointerInside: true }).shot).toBe(hover)
  })

  it('comes closer to the work while the pointer is elsewhere', () => {
    expect(goal({ working: work }).shot).toBe(work)
  })

  it('leaves the work alone while the pointer is over the setup', () => {
    expect(goal({ working: work, pointerInside: true }).shot).toBe(town)
  })

  it('does not approach the work under reduced motion', () => {
    expect(goal({ working: work, reduced: true })).toEqual({ shot: town, cut: true })
  })

  it('cuts instead of travelling under reduced motion', () => {
    expect(goal({ hovered: hover, reduced: true })).toEqual({ shot: hover, cut: true })
    expect(goal({ celebrating: party, reduced: true }).cut).toBe(true)
  })
})
