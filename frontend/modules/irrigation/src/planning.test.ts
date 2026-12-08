import { describe, expect, it } from 'vitest'
import type { QueryKey } from '@tanstack/react-query'
import { treeQueries } from '@green-ecolution/module-trees/public'
import { irrigationPlanning } from './planning'
import { treeStatesByIds } from './api/states'

const covered = (key: QueryKey) =>
  irrigationPlanning.invalidateOnStatusChange.some((root) =>
    root.every((part, index) => key[index] === part),
  )

describe('irrigation planning invalidation', () => {
  it('refreshes the watering states and the tree lists that a finished plan changes', () => {
    const listKey = treeQueries.list({
      filters: { 'irrigation.watering_status': ['bad'] },
    }).queryKey
    const markersKey = treeQueries.markers({
      bbox: { swLat: 54, swLng: 9, neLat: 55, neLng: 10 },
    }).queryKey

    expect(covered(treeStatesByIds(['t1']).queryKey)).toBe(true)
    expect(covered(listKey)).toBe(true)
    expect(covered(markersKey)).toBe(true)
  })
})
