import { describe, expect, it } from 'vitest'
import { clusterTarget } from './targets'

describe('targets', () => {
  it('builds an irrigation cluster target', () => {
    expect(clusterTarget('c1')).toEqual({ module: 'irrigation', kind: 'cluster', id: 'c1' })
  })
})
