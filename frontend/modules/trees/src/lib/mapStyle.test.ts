import { describe, expect, it } from 'vitest'
import { colorExpression } from '@green-ecolution/module-kit/components/map-gl/coloring'
import { markerFixtures } from '../testing/trees'
import { neutralColoring, NEUTRAL_TREE_COLOR, treePoints } from './mapStyle'

describe('treePoints', () => {
  it('keeps id, coordinates and number, and no state', () => {
    const [marker] = markerFixtures
    const [point] = treePoints([marker])

    expect(point).toEqual({
      id: marker.id,
      latitude: marker.latitude,
      longitude: marker.longitude,
      properties: { number: marker.number },
      selected: false,
    })
  })

  it('marks only the selected tree', () => {
    const points = treePoints(markerFixtures, markerFixtures[1].id)
    expect(points.map((p) => p.selected)).toEqual([false, true])
  })
})

describe('neutralColoring', () => {
  it('paints every tree the same color', () => {
    expect(colorExpression(neutralColoring)).toEqual(['to-color', NEUTRAL_TREE_COLOR])
  })
})
