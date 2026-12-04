import { Color } from 'three'
import { describe, expect, it } from 'vitest'
import { crownColor, crownTones } from './crown'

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

  it('lies between the two on the way', () => {
    const half = crownColor(0.5)
    const fresh = new Color(crownTones.fresh)
    const dry = new Color(crownTones.dry)
    expect(half.r).toBeGreaterThan(Math.min(fresh.r, dry.r))
    expect(half.r).toBeLessThan(Math.max(fresh.r, dry.r))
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
