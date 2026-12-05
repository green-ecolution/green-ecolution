import { Color } from 'three'
import { describe, expect, it } from 'vitest'
import { crownColor, crownDryness, crownTones, sensorTone } from './crown'

const hex = (color: Color) => color.getHexString()

describe('crownColor', () => {
  it('is fresh right after the stop', () => {
    expect(hex(crownColor(0))).toBe(new Color(crownTones.fresh).getHexString())
    expect(hex(crownColor(0, true))).toBe(new Color(crownTones.freshLit).getHexString())
  })

  it('is dry once the site is due', () => {
    expect(hex(crownColor(1))).toBe(new Color(crownTones.dry).getHexString())
    expect(hex(crownColor(1, true))).toBe(new Color(crownTones.dryLit).getHexString())
  })

  it.each([
    [false, crownTones.fresh],
    [true, crownTones.freshLit],
  ] as const)('stays fresh for the first half of the wait (lit: %s)', (lit, tone) => {
    expect(hex(crownColor(0.25, lit))).toBe(new Color(tone).getHexString())
    expect(hex(crownColor(0.5, lit))).toBe(new Color(tone).getHexString())
  })

  it.each([
    [false, crownTones.fresh, crownTones.dry],
    [true, crownTones.freshLit, crownTones.dryLit],
  ] as const)('lies strictly between the two at three quarters (lit: %s)', (lit, from, to) => {
    const between = crownColor(0.75, lit)
    const fresh = new Color(from)
    const dry = new Color(to)
    for (const channel of ['r', 'g', 'b'] as const) {
      if (fresh[channel] === dry[channel]) continue
      expect(between[channel]).toBeGreaterThan(Math.min(fresh[channel], dry[channel]))
      expect(between[channel]).toBeLessThan(Math.max(fresh[channel], dry[channel]))
    }
  })

  it('dries smoothly from the middle of the wait on', () => {
    let previous = crownDryness(0.5)
    expect(previous).toBe(0)
    for (let step = 51; step <= 100; step++) {
      const next = crownDryness(step / 100)
      expect(next).toBeGreaterThan(previous)
      expect(next - previous).toBeLessThan(0.04)
      previous = next
    }
    expect(previous).toBe(1)
  })

  it('stays within the two tones outside 0 to 1', () => {
    expect(hex(crownColor(-1))).toBe(hex(crownColor(0)))
    expect(hex(crownColor(2))).toBe(hex(crownColor(1)))
  })

  it('writes into the colour it is given', () => {
    const target = new Color()
    expect(crownColor(1, false, target)).toBe(target)
  })
})

describe('sensorTone', () => {
  it('is green while the crown is fresh', () => {
    expect(sensorTone(0, null)).toBe('ok')
    expect(sensorTone(0.5, null)).toBe('ok')
  })

  it('is yellow while the crown turns and red once it is dry', () => {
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

  it('follows the crown at its thresholds', () => {
    for (let step = 0; step <= 100; step++) {
      const due = step / 100
      const level = crownDryness(due)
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
