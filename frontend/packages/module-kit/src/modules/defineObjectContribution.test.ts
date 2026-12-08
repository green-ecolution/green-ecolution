import { describe, expect, expectTypeOf, it } from 'vitest'
import { defineObjectContribution } from './defineObjectContribution'
import type { ObjectContribution } from './types'

interface Shown {
  level: number
}

describe('defineObjectContribution', () => {
  it('define_object_contribution_keeps_the_state_type', () => {
    const contribution = defineObjectContribution<Shown>({
      kind: 'item',
      statesByIds: () => ({
        queryKey: ['x'],
        queryFn: () => Promise.resolve<Record<string, Shown>>({}),
      }),
      Badge: ({ state }) => {
        expectTypeOf(state).toEqualTypeOf<Shown | undefined>()
        return null
      },
    })

    expectTypeOf(contribution).toEqualTypeOf<ObjectContribution>()
    expect(contribution.kind).toBe('item')
  })
})
