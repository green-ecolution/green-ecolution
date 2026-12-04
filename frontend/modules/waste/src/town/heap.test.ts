import { describe, expect, it } from 'vitest'
import { bin } from './bins'
import { heapLevel, rubbish } from './heap'

describe('heapLevel', () => {
  it('is gone right after the bin was emptied', () => {
    expect(heapLevel(0, 0, false)).toBe(0)
  })

  it('stands full once the bin is due', () => {
    expect(heapLevel(1, 0, false)).toBe(1)
  })

  it('stays away for the first half of the wait', () => {
    expect(heapLevel(0.25, 0, false)).toBe(0)
    expect(heapLevel(0.5, 0, false)).toBe(0)
  })

  it('grows smoothly from the middle of the wait on', () => {
    let previous = heapLevel(0.5, 0, false)
    for (let step = 51; step <= 100; step++) {
      const next = heapLevel(step / 100, 0, false)
      expect(next).toBeGreaterThan(previous)
      expect(next - previous).toBeLessThan(0.04)
      previous = next
    }
    expect(previous).toBe(1)
  })

  it('shrinks to nothing over the stop', () => {
    let previous = heapLevel(1, 0, true)
    expect(previous).toBe(1)
    for (let step = 1; step <= 20; step++) {
      const next = heapLevel(1, step / 20, true)
      expect(next).toBeLessThan(previous)
      previous = next
    }
    expect(previous).toBe(0)
  })

  it('only shrinks while the bin is served', () => {
    expect(heapLevel(1, 0.5, false)).toBe(1)
  })

  it('stays within 0 and 1 outside the range', () => {
    expect(heapLevel(-1, 0, false)).toBe(0)
    expect(heapLevel(2, 0, false)).toBe(1)
    expect(heapLevel(1, 2, true)).toBe(0)
    expect(heapLevel(1, -1, true)).toBe(1)
  })
})

// A site stands 5 off the middle of its road, whose carriageway is 2.5 wide each side.
const CARRIAGEWAY_GAP = 2.5

describe('bin size', () => {
  it('keeps the bin and the heap round it off the carriageway', () => {
    const reach = Math.max(
      bin.lidRadius,
      ...rubbish.map(({ at, radius }) => Math.hypot(at[0], at[2]) + radius),
    )
    expect(reach).toBeLessThan(CARRIAGEWAY_GAP)
  })
})
