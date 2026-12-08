import { describe, it, expect } from 'vitest'
import type { MapColoring } from '@green-ecolution/module-kit/components/map-gl/coloring'
import { binFillContribution } from '../contribution'
import { FILL_STATE_COLORS, fillStateColoring } from './mapStyle'

const colorOf = ({ groups, fallback }: MapColoring, value: string) =>
  groups.flat().find((entry) => entry.value === value)?.color ?? fallback

describe('fill state coloring', () => {
  const toValue = (state?: { fillState: 'full' | 'unknown' }) =>
    binFillContribution.coloring?.toValue(state) ?? ''

  it('colors a bin without a state answer neutral, not unknown', () => {
    const color = colorOf(fillStateColoring, toValue(undefined))

    expect(color).not.toBe(FILL_STATE_COLORS.unknown)
    expect(color).toBe(fillStateColoring.fallback)
  })

  it('keeps the unknown color for a state that says unknown', () => {
    expect(colorOf(fillStateColoring, toValue({ fillState: 'unknown' }))).toBe(
      FILL_STATE_COLORS.unknown,
    )
  })

  it('lists no legend entry for a missing state', () => {
    expect(fillStateColoring.groups.flat().map(({ value }) => value)).not.toContain(toValue())
  })
})
