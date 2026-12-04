import { describe, expect, it } from 'vitest'
import { MARKER_SIZE, MARKER_STEP, spreadMarkers, type ScreenSpot } from './markerPlacement'

const spread = (spots: ScreenSpot[]) => {
  spreadMarkers(spots, spots.length)
  return spots
}

describe('spreadMarkers', () => {
  it('leaves a single marker where it is', () => {
    expect(spread([[120, 80]])).toEqual([[120, 80]])
  })

  it('moves the later of two markers that cover each other aside by a fixed step', () => {
    const spots = spread([
      [120, 80],
      [120 + MARKER_SIZE / 2, 80 + 4],
    ])

    expect(spots[0]).toEqual([120, 80])
    expect(spots[1]).toEqual([120 + MARKER_SIZE / 2 + MARKER_STEP, 84])
  })

  it('leaves markers alone that are their size apart', () => {
    const spots: ScreenSpot[] = [
      [120, 80],
      [120 + MARKER_SIZE, 80],
      [120, 80 + MARKER_SIZE],
    ]

    expect(spread(spots.map(([x, y]) => [x, y]))).toEqual(spots)
  })

  it('tries a step to either side, then two, until it covers none before it', () => {
    const spots = spread([
      [100, 50],
      [100, 50],
      [100, 50],
      [100, 50],
    ])

    expect(spots).toEqual([
      [100, 50],
      [100 + MARKER_STEP, 50],
      [100 - MARKER_STEP, 50],
      [100 + 2 * MARKER_STEP, 50],
    ])
  })

  it('reads only the first count spots', () => {
    const spots: ScreenSpot[] = [
      [100, 50],
      [100, 50],
    ]
    spreadMarkers(spots, 1)

    expect(spots[1]).toEqual([100, 50])
  })
})
