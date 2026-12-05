import { describe, expect, it } from 'vitest'
import { MARKER_SIZE, MARKER_STEP, spreadMarkers, type ScreenSpot } from './markerPlacement'

const STAGE_WIDTH = 600

const spread = (spots: ScreenSpot[]) => {
  spreadMarkers(spots, spots.length, STAGE_WIDTH)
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
    spreadMarkers(spots, 1, STAGE_WIDTH)

    expect(spots[1]).toEqual([100, 50])
  })

  it('never moves a marker off the stage', () => {
    const edge = STAGE_WIDTH - MARKER_SIZE / 2

    expect(
      spread([
        [edge, 50],
        [edge, 50],
      ]),
    ).toEqual([
      [edge, 50],
      [edge - MARKER_STEP, 50],
    ])
  })

  it('keeps a moved marker on the side it took while that side stays free', () => {
    const sides: number[] = []
    const frame = (other: number): ScreenSpot[] => {
      const spots: ScreenSpot[] = [
        [100, 50],
        [other, 50],
        [100, 50],
      ]
      spreadMarkers(spots, 3, STAGE_WIDTH, sides)
      return spots
    }

    expect(frame(100 + MARKER_STEP)[2]).toEqual([100 - MARKER_STEP, 50])
    expect(frame(100 + 2 * MARKER_STEP)[2]).toEqual([100 - MARKER_STEP, 50])
  })

  it('moves a marker whose side was taken to the free spot nearest that side', () => {
    const sides: number[] = []
    const frame = (other: number): ScreenSpot[] => {
      const spots: ScreenSpot[] = [
        [100, 50],
        [other, 50],
        [100, 50],
      ]
      spreadMarkers(spots, 3, STAGE_WIDTH, sides)
      return spots
    }

    expect(frame(500)[2]).toEqual([100 + MARKER_STEP, 50])
    expect(frame(100 + MARKER_STEP)[2]).toEqual([100 + 2 * MARKER_STEP, 50])
  })

  it('returns a marker to its own spot once that is free again', () => {
    const sides: number[] = []
    spreadMarkers(
      [
        [100, 50],
        [100, 50],
      ],
      2,
      STAGE_WIDTH,
      sides,
    )
    const spots: ScreenSpot[] = [
      [100, 50],
      [100 + MARKER_SIZE, 50],
    ]
    spreadMarkers(spots, 2, STAGE_WIDTH, sides)

    expect(spots[1]).toEqual([100 + MARKER_SIZE, 50])
  })

  it('leaves a marker where it is when no free spot on the stage is left', () => {
    const spots: ScreenSpot[] = [
      [MARKER_SIZE / 2, 50],
      [MARKER_SIZE / 2, 50],
    ]
    spreadMarkers(spots, 2, MARKER_SIZE)

    expect(spots[1]).toEqual([MARKER_SIZE / 2, 50])
  })
})
