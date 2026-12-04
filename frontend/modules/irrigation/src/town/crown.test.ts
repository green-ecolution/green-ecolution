import { Color } from 'three'
import { describe, expect, it } from 'vitest'
import { crownColor, crownDryness, crownTones } from './crown'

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
