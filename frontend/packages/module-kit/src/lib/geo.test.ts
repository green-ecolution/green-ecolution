import { describe, expect, it } from 'vitest'
import { boundsOf, distanceMeters } from './geo'

describe('distanceMeters', () => {
  it('is zero for the same point', () => {
    const p = { latitude: 54.7836, longitude: 9.4321 }
    expect(distanceMeters(p, p)).toBe(0)
  })

  it('measures Flensburg to Kiel', () => {
    const d = distanceMeters(
      { latitude: 54.7836, longitude: 9.4321 },
      { latitude: 54.3233, longitude: 10.1228 },
    )
    expect(Math.abs(d - 67_850) / 67_850).toBeLessThan(0.01)
  })
})

describe('boundsOf', () => {
  it('is undefined without points', () => {
    expect(boundsOf([])).toBeUndefined()
  })

  it('spans all points as [[minLng, minLat], [maxLng, maxLat]]', () => {
    expect(
      boundsOf([
        { latitude: 54.1, longitude: 9.5 },
        { latitude: 54.3, longitude: 9.2 },
      ]),
    ).toEqual([
      [9.2, 54.1],
      [9.5, 54.3],
    ])
  })
})
