import { describe, expect, it } from 'vitest'
import { townDressing } from './dressing'
import { dressedGeometry, padMarksGeometry } from './townGeometry'
import { PLOTS } from './townPlan'

const claiming = (indexes: number[]) =>
  townDressing(indexes.map((index) => ({ sites: [], plot: PLOTS[index], line: null })))

describe('dressedGeometry', () => {
  it.each([[[]], [[0]], [[1]], [[0, 1, 2, 3]]])(
    'builds the town with plots %j claimed',
    (plots) => {
      const { town, shadow } = dressedGeometry(claiming(plots))

      expect(town.getAttribute('position').count).toBeGreaterThan(0)
      expect(shadow).toBeDefined()
    },
  )

  it('casts no shadow once the park plants are gone', () => {
    expect(dressedGeometry(claiming([0])).shadow.getAttribute('position')).toBeUndefined()
  })

  it('builds a dressing once', () => {
    expect(dressedGeometry(claiming([2]))).toBe(dressedGeometry(claiming([2])))
  })
})

describe('padMarksGeometry', () => {
  it.each(PLOTS.map((plot, index) => [index, plot] as const))(
    'marks the corners of plot %i',
    (_, plot) => {
      expect(padMarksGeometry(plot).getAttribute('position').count).toBeGreaterThan(0)
    },
  )
})
