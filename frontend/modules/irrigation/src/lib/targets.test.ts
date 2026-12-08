import { describe, expect, it } from 'vitest'
import { TREE_KIND as TREES_TREE_KIND, TREES } from '@green-ecolution/module-trees/public'
import { clusterTarget, TREE_KIND, TREES_MODULE } from './targets'

describe('targets', () => {
  it('builds an irrigation cluster target', () => {
    expect(clusterTarget('c1')).toEqual({ module: 'irrigation', kind: 'cluster', id: 'c1' })
  })

  it('spells the trees inventory the way trees publishes it', () => {
    expect(TREES_MODULE).toBe(TREES)
    expect(TREE_KIND).toBe(TREES_TREE_KIND)
  })
})
