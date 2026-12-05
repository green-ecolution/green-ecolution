import { describe, expect, it } from 'vitest'
import { SITE_ROAD_CLEARANCE } from '@green-ecolution/module-kit/components/town/measures'
import { bin } from './bins'
import { heapLevel, rubbish, sensorTone } from './heap'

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

describe('bin size', () => {
  it('keeps the bin and the heap round it off the carriageway', () => {
    const reach = Math.max(
      bin.lidRadius,
      ...rubbish.map(({ at, radius }) => Math.hypot(at[0], at[2]) + radius),
    )
    expect(reach).toBeLessThan(SITE_ROAD_CLEARANCE)
  })
})

describe('sensorTone', () => {
  it('is green while the bin is clear', () => {
    expect(sensorTone(0, null)).toBe('ok')
    expect(sensorTone(0.5, null)).toBe('ok')
  })

  it('is yellow while the heap grows and red once the bin is due', () => {
    expect(sensorTone(0.6, null)).toBe('warn')
    expect(sensorTone(1, null)).toBe('alert')
  })

  it('never gets greener as the wait goes on', () => {
    const rank = { ok: 0, warn: 1, alert: 2, info: 3 }
    let previous = 0
    for (let step = 0; step <= 100; step++) {
      const next = rank[sensorTone(step / 100, null)]
      expect(next).toBeGreaterThanOrEqual(previous)
      previous = next
    }
  })

  it('changes at the pinned values of due', () => {
    expect(sensorTone(0.54, null)).toBe('ok')
    expect(sensorTone(0.55, null)).toBe('warn')
    expect(sensorTone(0.69, null)).toBe('warn')
    expect(sensorTone(0.7, null)).toBe('alert')
  })

  it('is red for every due a vehicle leaves its berth with while two modules drive', () => {
    // 0.717 is the lowest due at departure with the two modules that exist (only the second
    // module's step done); 0.746 only holds with every step done. Four or more kerb modules with
    // open steps go below 0.70, where the light can still be yellow: the core guarantees no floor.
    expect(sensorTone(0.717, null)).toBe('alert')
    expect(sensorTone(0.72, null)).toBe('alert')
    expect(sensorTone(0.73, null)).toBe('alert')
    for (let step = 72; step <= 100; step++) expect(sensorTone(step / 100, null)).toBe('alert')
  })

  it('follows the heap at its thresholds', () => {
    for (let step = 0; step <= 100; step++) {
      const due = step / 100
      const level = heapLevel(due, 0, false)
      const tone = sensorTone(due, null)
      expect(tone === 'ok').toBe(level < 0.02)
      expect(tone === 'alert').toBe(level >= 0.35)
    }
  })

  it('stays red at the start of the stop and turns green towards its end', () => {
    expect(sensorTone(0, 0)).toBe('alert')
    expect(sensorTone(0, 0.3)).toBe('alert')
    expect(sensorTone(0, 0.9)).toBe('ok')
    expect(sensorTone(0, 1)).toBe('ok')
  })

  it('is green right after the stop', () => {
    expect(sensorTone(0, null)).toBe('ok')
    expect(sensorTone(0.05, null)).toBe('ok')
  })
})
