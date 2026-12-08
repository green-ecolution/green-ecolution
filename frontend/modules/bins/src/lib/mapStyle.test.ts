import { describe, expect, it } from 'vitest'
import { colorExpression } from '@green-ecolution/module-kit/components/map-gl/coloring'
import { binFixtures } from '../testing/bins'
import { binPoints, neutralColoring, NEUTRAL_BIN_COLOR } from './mapStyle'

describe('binPoints', () => {
  it('keeps id, coordinates and number', () => {
    const [bin] = binFixtures
    const [point] = binPoints([bin])

    expect(point).toEqual({
      id: bin.id,
      latitude: bin.latitude,
      longitude: bin.longitude,
      properties: { number: bin.number },
      selected: false,
    })
  })

  it('marks only the selected bin', () => {
    const [first, second] = binFixtures
    const points = binPoints([first, second], second.id)

    expect(points.map((p) => p.selected)).toEqual([false, true])
  })

  it('returns no points for no bins', () => {
    expect(binPoints([])).toEqual([])
  })
})

describe('neutralColoring', () => {
  it('paints every bin the same color', () => {
    expect(colorExpression(neutralColoring)).toEqual(['to-color', NEUTRAL_BIN_COLOR])
  })
})
