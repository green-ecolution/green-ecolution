import { describe, expect, it } from 'vitest'
import { sectionOrder, type SectionKey } from './sectionOrder'
import type { SetupPhase } from './setup/setupMemory'

const ALL: ReadonlySet<SectionKey> = new Set(['figures', 'mine', 'attention', 'today', 'map'])
const NONE: ReadonlySet<SectionKey> = new Set()

const hidden = (hasOwnPlans: boolean, canPlan: boolean) =>
  sectionOrder({ hasOwnPlans, canPlan, setupPhase: 'hidden', filled: NONE })

describe('sectionOrder', () => {
  it('puts the own plans first and drops the day overview for a driver', () => {
    expect(hidden(true, false)).toEqual(['mine', 'figures', 'attention', 'map'])
  })

  it('keeps the day overview below the own plans for a planner', () => {
    expect(hidden(true, true)).toEqual(['mine', 'figures', 'attention', 'today', 'map'])
  })

  it('leads with the figures and shows today for a planner without own plans', () => {
    expect(hidden(false, true)).toEqual(['figures', 'attention', 'today', 'map'])
  })

  it('shows today to someone who neither plans nor has own plans', () => {
    expect(hidden(false, false)).toEqual(['figures', 'attention', 'today', 'map'])
  })

  it('shows every section without the setup while it is hidden, filled or not', () => {
    for (const filled of [ALL, NONE]) {
      expect(
        sectionOrder({ hasOwnPlans: false, canPlan: true, setupPhase: 'hidden', filled }),
      ).toEqual(['figures', 'attention', 'today', 'map'])
    }
  })

  it.each<SetupPhase>(['setup', 'finale'])(
    'shows only the setup and the filled sections during %s',
    (setupPhase) => {
      expect(sectionOrder({ hasOwnPlans: false, canPlan: true, setupPhase, filled: NONE })).toEqual(
        ['setup'],
      )
      expect(
        sectionOrder({
          hasOwnPlans: false,
          canPlan: true,
          setupPhase,
          filled: new Set(['attention', 'map']),
        }),
      ).toEqual(['setup', 'attention', 'map'])
      for (const hasOwnPlans of [true, false]) {
        for (const canPlan of [true, false]) {
          expect(sectionOrder({ hasOwnPlans, canPlan, setupPhase, filled: ALL })).toEqual([
            'setup',
            ...hidden(hasOwnPlans, canPlan),
          ])
        }
      }
    },
  )

  it('keeps the day overview of a driver out even when today has plans', () => {
    expect(
      sectionOrder({ hasOwnPlans: true, canPlan: false, setupPhase: 'setup', filled: ALL }),
    ).not.toContain('today')
  })

  it('never lists a section twice', () => {
    for (const hasOwnPlans of [true, false]) {
      for (const canPlan of [true, false]) {
        for (const setupPhase of ['hidden', 'setup', 'finale'] as const) {
          const order = sectionOrder({ hasOwnPlans, canPlan, setupPhase, filled: ALL })
          expect(new Set(order).size).toBe(order.length)
        }
      }
    }
  })
})
