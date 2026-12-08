import { describe, expect, it } from 'vitest'
import { isTreeTarget, treeTarget } from './targets'

describe('targets', () => {
  it('builds a trees tree target', () => {
    expect(treeTarget('t1')).toEqual({ module: 'trees', kind: 'tree', id: 't1' })
  })

  it('recognises only trees of the trees module', () => {
    expect(isTreeTarget(treeTarget('t1'))).toBe(true)
    expect(isTreeTarget({ module: 'irrigation', kind: 'tree', id: 't1' })).toBe(false)
    expect(isTreeTarget({ module: 'trees', kind: 'cluster', id: 'c1' })).toBe(false)
    expect(isTreeTarget(null)).toBe(false)
  })
})
