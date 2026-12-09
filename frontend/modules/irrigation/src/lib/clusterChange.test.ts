import { describe, expect, it } from 'vitest'
import type { QueryKey } from '@tanstack/react-query'
import { treeQueries } from '@green-ecolution/module-trees/public'
import { clusterQueries } from '../api/queries'
import { treeStatesByIds, treeStatesInBbox } from '../api/states'
import { clusterChangeRoots } from './clusterChange'

const covered = (key: QueryKey) =>
  clusterChangeRoots.some((root) => root.every((part, index) => key[index] === part))

describe('cluster change invalidation', () => {
  it('refreshes what follows the members of a group', () => {
    expect(covered(clusterQueries.detail('c1').queryKey)).toBe(true)
    expect(covered(clusterQueries.sensors('c1').queryKey)).toBe(true)
    expect(covered(treeStatesByIds(['t1']).queryKey)).toBe(true)
    expect(covered(treeStatesInBbox('54,9,55,10').queryKey)).toBe(true)
    expect(covered(treeQueries.detail('t1').queryKey)).toBe(true)
    expect(covered(treeQueries.list({ filters: { 'irrigation.cluster': ['c1'] } }).queryKey)).toBe(
      true,
    )
  })
})
