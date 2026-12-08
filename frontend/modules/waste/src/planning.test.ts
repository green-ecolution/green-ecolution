import { describe, it, expect } from 'vitest'
import { binQueries } from '@green-ecolution/module-bins/public'
import { wastePlanning } from './planning'

describe('waste planning invalidation', () => {
  it('refreshes the bins list that a finished tour changes', () => {
    const listKey = binQueries.list({ filters: { 'waste.fill_state': ['full'] } }).queryKey

    const covered = wastePlanning.invalidateOnStatusChange.some((root) =>
      root.every((part, index) => listKey[index] === part),
    )

    expect(covered).toBe(true)
  })
})
