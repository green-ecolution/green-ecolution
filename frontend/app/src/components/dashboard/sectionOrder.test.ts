import { describe, expect, it } from 'vitest'
import { sectionOrder } from './sectionOrder'

describe('sectionOrder', () => {
  it('puts the own plans first and drops the day overview for a driver', () => {
    expect(sectionOrder({ hasOwnPlans: true, canPlan: false, isEmptyTenant: false })).toEqual([
      'mine',
      'figures',
      'attention',
      'map',
    ])
  })

  it('keeps the day overview below the own plans for a planner', () => {
    expect(sectionOrder({ hasOwnPlans: true, canPlan: true, isEmptyTenant: false })).toEqual([
      'mine',
      'figures',
      'attention',
      'today',
      'map',
    ])
  })

  it('leads with the figures and shows today for a planner without own plans', () => {
    expect(sectionOrder({ hasOwnPlans: false, canPlan: true, isEmptyTenant: false })).toEqual([
      'figures',
      'attention',
      'today',
      'map',
    ])
  })

  it('shows today to someone who neither plans nor has own plans', () => {
    expect(sectionOrder({ hasOwnPlans: false, canPlan: false, isEmptyTenant: false })).toEqual([
      'figures',
      'attention',
      'today',
      'map',
    ])
  })

  it('puts the setup first for an empty tenant', () => {
    for (const hasOwnPlans of [true, false]) {
      for (const canPlan of [true, false]) {
        const order = sectionOrder({ hasOwnPlans, canPlan, isEmptyTenant: true })
        expect(order[0]).toBe('setup')
        expect(order.slice(1)).toEqual(sectionOrder({ hasOwnPlans, canPlan, isEmptyTenant: false }))
      }
    }
  })

  it('never lists a section twice', () => {
    for (const hasOwnPlans of [true, false]) {
      for (const canPlan of [true, false]) {
        for (const isEmptyTenant of [true, false]) {
          const order = sectionOrder({ hasOwnPlans, canPlan, isEmptyTenant })
          expect(new Set(order).size).toBe(order.length)
        }
      }
    }
  })
})
