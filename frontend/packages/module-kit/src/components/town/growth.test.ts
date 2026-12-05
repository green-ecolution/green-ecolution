import { describe, expect, it } from 'vitest'
import { easeOut, siteGrowth } from './growth'

describe('easeOut', () => {
  it('runs from 0 to 1 and slows down towards the end', () => {
    expect(easeOut(0)).toBe(0)
    expect(easeOut(1)).toBe(1)
    expect(easeOut(0.5)).toBeCloseTo(0.875)
  })

  it('stays within 0 and 1 outside the range', () => {
    expect(easeOut(-1)).toBe(0)
    expect(easeOut(2)).toBe(1)
  })
})

describe('siteGrowth', () => {
  it('follows the module for a single site', () => {
    expect(siteGrowth(0.3, 0, 1)).toBe(0.3)
    expect(siteGrowth(1.4, 0, 1)).toBe(1)
    expect(siteGrowth(-0.2, 0, 0)).toBe(0)
  })

  it('starts the first site at once and the last halfway', () => {
    expect(siteGrowth(0, 0, 4)).toBe(0)
    expect(siteGrowth(0.5, 0, 4)).toBe(1)
    expect(siteGrowth(0.5, 3, 4)).toBe(0)
    expect(siteGrowth(1, 3, 4)).toBe(1)
  })

  it('gives every site the same share of the way', () => {
    expect(siteGrowth(0.25, 0, 3)).toBeCloseTo(0.5)
    expect(siteGrowth(0.5, 1, 3)).toBeCloseTo(0.5)
    expect(siteGrowth(0.75, 2, 3)).toBeCloseTo(0.5)
  })

  it('brings the sites up one after the other', () => {
    for (let grown = 0; grown <= 1; grown += 0.05) {
      for (let index = 1; index < 5; index++) {
        expect(siteGrowth(grown, index, 5)).toBeLessThanOrEqual(siteGrowth(grown, index - 1, 5))
      }
    }
  })
})
