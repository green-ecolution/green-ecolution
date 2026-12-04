import { describe, expect, it } from 'vitest'
import { townDressing } from './dressing'
import type { TownGround } from './sites'
import { blocks, PLOTS, POSTS, scenery, SITES, tourPath } from './townPlan'

const plotGround = (index: number): TownGround => ({ sites: [], plot: PLOTS[index], line: null })

describe('townDressing', () => {
  it('keeps the town as it is while no ground claims a plot', () => {
    const dressing = townDressing([
      { sites: SITES.slice(0, 4), plot: null, line: null },
      { sites: [], plot: null, line: { path: tourPath, posts: POSTS } },
    ])

    expect(dressing).toEqual({ blocks, scenery, pads: [] })
  })

  it('clears the park plants off a claimed lawn and lays a pad there', () => {
    const dressing = townDressing([plotGround(0)])

    expect(dressing.scenery).toEqual([])
    expect(dressing.blocks).toEqual(blocks)
    expect(dressing.pads).toEqual([PLOTS[0]])
  })

  it('takes the block off a claimed block plot and leaves the others standing', () => {
    const [x, z] = PLOTS[2].at
    const dressing = townDressing([plotGround(2)])

    expect(dressing.blocks).toHaveLength(blocks.length - 1)
    expect(dressing.blocks).not.toContainEqual(expect.objectContaining({ x, z }))
    expect(dressing.scenery).toEqual(scenery)
    expect(dressing.pads).toEqual([PLOTS[2]])
  })

  it('clears every claimed plot', () => {
    const dressing = townDressing(PLOTS.map((_, index) => plotGround(index)))

    expect(dressing.blocks).toHaveLength(blocks.length - 3)
    expect(dressing.scenery).toEqual([])
    expect(dressing.pads).toEqual(PLOTS)
  })
})
