import { describe, expect, it } from 'vitest'
import { DRIVE_CYCLE, ease, truckPose } from './buildTown'

describe('truckPose', () => {
  it('waits in the bay facing the road', () => {
    const pose = truckPose(0)
    expect(pose.x).toBeCloseTo(-5.3)
    expect(pose.z).toBeCloseTo(13.5)
    expect(pose.heading).toBeCloseTo(Math.PI / 2)
  })

  it('reaches the street trees halfway through the cycle and is back in the bay at its end', () => {
    const there = truckPose(DRIVE_CYCLE / 2)
    expect(there.x).toBeCloseTo(8.2)
    expect(there.z).toBeCloseTo(1)

    const back = truckPose(DRIVE_CYCLE - 0.001)
    expect(back.x).toBeCloseTo(-5.3, 1)
    expect(back.z).toBeCloseTo(13.5, 1)
  })
})

describe('ease', () => {
  it('clamps outside zero and one', () => {
    expect(ease(-1)).toBe(0)
    expect(ease(2)).toBe(1)
  })
})
