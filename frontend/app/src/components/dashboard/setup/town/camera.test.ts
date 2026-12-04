import { describe, expect, it } from 'vitest'
import {
  boxCentre,
  cameraGoal,
  OVERVIEW_MARGIN,
  overviewZoom,
  screenBox,
  type CameraInput,
  type Shot,
} from './camera'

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

describe('screenBox', () => {
  it('measures points across and up the screen of a camera looking along -(1, 1, 1)', () => {
    const box = screenBox([
      [0, 0, 0],
      [1, 0, -1],
      [0, 3, 0],
    ])
    expect(box.left).toBeCloseTo(0)
    expect(box.right).toBeCloseTo(Math.SQRT2)
    expect(box.bottom).toBeCloseTo(0)
    expect(box.top).toBeCloseTo(6 / Math.sqrt(6))
  })

  it('does not move a point along the view', () => {
    const near = screenBox([[2, 1, 0]])
    const far = screenBox([[7, 6, 5]])
    expect(far.left).toBeCloseTo(near.left)
    expect(far.top).toBeCloseTo(near.top)
  })
})

describe('boxCentre', () => {
  it('names a world point that shows in the middle of the box', () => {
    const box = screenBox([
      [-4, 0, 9],
      [12, 5, -3],
      [0, -1, 0],
    ])
    const centre = screenBox([boxCentre(box)])
    expect(centre.left).toBeCloseTo((box.left + box.right) / 2)
    expect(centre.top).toBeCloseTo((box.bottom + box.top) / 2)
  })
})

describe('overviewZoom', () => {
  const box = { left: -50, right: 50, bottom: -25, top: 25 }

  it.each([
    ['tall', 800, 1200],
    ['wide', 1600, 500],
    ['phone', 390, 292],
  ])('fits the box with a margin into a %s stage', (_, width, height) => {
    const zoom = overviewZoom(width, height, box)
    const across = 100 * zoom + 2 * OVERVIEW_MARGIN
    const up = 50 * zoom + 2 * OVERVIEW_MARGIN
    expect(across).toBeLessThanOrEqual(width + 1e-9)
    expect(up).toBeLessThanOrEqual(height + 1e-9)
    expect(Math.max(across / width, up / height)).toBeCloseTo(1)
  })

  it('follows the stage when it changes', () => {
    expect(overviewZoom(800, 1200, box)).toBeLessThan(overviewZoom(1200, 1200, box))
    expect(overviewZoom(1600, 500, box)).toBeLessThan(overviewZoom(1600, 800, box))
  })

  it('stays positive on a stage too small for the margin', () => {
    expect(overviewZoom(0, 0, box)).toBeGreaterThan(0)
  })
})
