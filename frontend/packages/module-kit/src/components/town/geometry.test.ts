import { describe, expect, it } from 'vitest'
import { merged, painted, placed, unitBox, unitLobe } from './geometry'

describe('merged', () => {
  it('carries one colour per vertex of every painted part', () => {
    const box = painted(unitBox, placed([0, 0.5, 0], [1, 1, 1]), '#FF0000')
    const lobe = painted(unitLobe, placed([0, 2, 0], [0.8, 0.8, 0.8]), '#00FF00')

    const geometry = merged([box, lobe])

    const vertices = box.attributes.position.count + lobe.attributes.position.count
    expect(geometry.attributes.position.count).toBe(vertices)
    expect(geometry.attributes.color.count).toBe(vertices)
    expect(geometry.attributes.color.getX(0)).toBe(1)
    expect(geometry.attributes.color.getY(vertices - 1)).toBe(1)
  })
})
