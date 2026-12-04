import { describe, expect, it } from 'vitest'
import {
  fractionNear,
  pathLength,
  pointAlong,
  roundedPath,
  vehiclePose,
  type GroundPoint,
} from './path'

const corner: GroundPoint[] = [
  [0, 0],
  [0, 10],
  [10, 10],
]

describe('roundedPath', () => {
  it('keeps start and end and cuts the corner', () => {
    const path = roundedPath(corner, 2)
    expect(path[0]).toEqual([0, 0])
    expect(path[path.length - 1]).toEqual([10, 10])
    expect(path).toContainEqual([0, 8])
    expect(path).toContainEqual([2, 10])
    expect(path).not.toContainEqual([0, 10])
  })

  it('never rounds further than the middle of a leg', () => {
    const path = roundedPath(corner, 50)
    expect(path).toContainEqual([0, 5])
    expect(path).toContainEqual([5, 10])
  })

  it('leaves a path without a corner unchanged', () => {
    expect(
      roundedPath(
        [
          [0, 0],
          [4, 0],
        ],
        2,
      ),
    ).toEqual([
      [0, 0],
      [4, 0],
    ])
  })
})

describe('pathLength', () => {
  it('sums the legs', () => {
    expect(pathLength(corner)).toBe(20)
  })
})

describe('pointAlong', () => {
  it('returns position and heading', () => {
    expect(pointAlong(corner, 0.25)).toEqual({ at: [0, 5], heading: 0 })
    const second = pointAlong(corner, 0.75)
    expect(second.at).toEqual([5, 10])
    expect(second.heading).toBeCloseTo(Math.PI / 2)
  })

  it('stops at the ends', () => {
    expect(pointAlong(corner, -1).at).toEqual([0, 0])
    expect(pointAlong(corner, 2).at).toEqual([10, 10])
  })
})

describe('vehiclePose', () => {
  const wheelbase = 4
  const samples = Array.from({ length: 101 }, (_, index) => index / 100)

  it('faces along a straight everywhere, the ends included', () => {
    const diagonal: GroundPoint[] = [
      [0, 0],
      [10, 10],
      [20, 20],
    ]
    for (const t of samples) {
      const pose = vehiclePose(diagonal, t, wheelbase)
      expect(pose.heading).toBeCloseTo(Math.PI / 4)
      expect(pose.at[0]).toBeCloseTo(pointAlong(diagonal, t).at[0])
      expect(pose.at[1]).toBeCloseTo(pointAlong(diagonal, t).at[1])
    }
  })

  it('turns only once the front axle reaches the corner, and in one direction only', () => {
    // The corner lies at half the length, 20 in all; the axles are 2 either side.
    for (const t of samples.filter((t) => t <= 0.4)) {
      expect(vehiclePose(corner, t, wheelbase).heading).toBeCloseTo(0)
    }
    for (const t of samples.filter((t) => t >= 0.6)) {
      expect(vehiclePose(corner, t, wheelbase).heading).toBeCloseTo(Math.PI / 2)
    }
    const turning = samples
      .filter((t) => t > 0.4 && t < 0.6)
      .map((t) => vehiclePose(corner, t, wheelbase).heading)
    turning.slice(1).forEach((heading, index) => {
      expect(heading).toBeGreaterThan(turning[index])
    })
  })

  it('depends only on path, position and wheelbase', () => {
    const path = roundedPath(corner, 3)
    const forwards = samples.map((t) => vehiclePose(path, t, wheelbase))
    const backwards = [...samples].reverse().map((t) => vehiclePose(path, t, wheelbase))
    const jumping = samples.map((_, index) =>
      vehiclePose(path, samples[(index * 37) % samples.length], wheelbase),
    )
    expect(backwards.reverse()).toEqual(forwards)
    samples.forEach((_, index) => {
      expect(jumping[index]).toEqual(forwards[(index * 37) % samples.length])
    })
  })

  it('never stands further than half a wheelbase off the path', () => {
    for (const path of [corner, roundedPath(corner, 3)]) {
      for (const t of samples) {
        const { at } = vehiclePose(path, t, wheelbase)
        const nearest = pointAlong(path, fractionNear(path, at)).at
        expect(Math.hypot(at[0] - nearest[0], at[1] - nearest[1])).toBeLessThanOrEqual(
          wheelbase / 2,
        )
      }
    }
  })
})

describe('fractionNear', () => {
  it('finds the point of the path nearest to a given one', () => {
    expect(fractionNear(corner, [3, 5])).toBeCloseTo(0.25)
    expect(fractionNear(corner, [5, 13])).toBeCloseTo(0.75)
  })
})
