import { describe, expect, it } from 'vitest'
import { sectionOrder } from './sectionOrder'

describe('sectionOrder', () => {
  it('puts the own plans first for someone with own plans', () => {
    expect(sectionOrder({ hasOwnPlans: true, isEmptyTenant: false })).toEqual([
      'mine',
      'figures',
      'attention',
      'map',
    ])
  })

  it('leads with the figures and shows today for the office', () => {
    expect(sectionOrder({ hasOwnPlans: false, isEmptyTenant: false })).toEqual([
      'figures',
      'attention',
      'today',
      'map',
    ])
  })

  it('puts the setup first for an empty tenant', () => {
    expect(sectionOrder({ hasOwnPlans: false, isEmptyTenant: true })[0]).toBe('setup')
    expect(sectionOrder({ hasOwnPlans: true, isEmptyTenant: true })[0]).toBe('setup')
  })

  it('never lists a section twice', () => {
    for (const hasOwnPlans of [true, false]) {
      for (const isEmptyTenant of [true, false]) {
        const order = sectionOrder({ hasOwnPlans, isEmptyTenant })
        expect(new Set(order).size).toBe(order.length)
      }
    }
  })
})
