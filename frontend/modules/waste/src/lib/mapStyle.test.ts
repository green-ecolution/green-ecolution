import { describe, expect, it } from 'vitest'
import { wasteBinFixtures } from '../test/handlers'
import { binPoints } from './mapStyle'

describe('binPoints', () => {
  it('keeps id, coordinates, number and fill state', () => {
    const [bin] = wasteBinFixtures
    const [point] = binPoints([bin])

    expect(point).toEqual({
      id: bin.id,
      latitude: bin.latitude,
      longitude: bin.longitude,
      properties: { number: bin.number, fillState: bin.fillState },
      selected: false,
    })
  })

  it('marks only the selected bin', () => {
    const [first, second] = wasteBinFixtures
    const points = binPoints([first, second], second.id)

    expect(points.map((p) => p.selected)).toEqual([false, true])
  })

  it('returns no points for no bins', () => {
    expect(binPoints([])).toEqual([])
  })
})
