import { describe, expect, it } from 'vitest'
import { pathLength, vehiclePose } from '@green-ecolution/module-kit/components/town/path'
import type { TownSite } from '@green-ecolution/module-kit/components/town/types'
import { WHEELBASE } from '@green-ecolution/module-kit/components/town/VehicleBase'
import { cycleSeconds, tourFrame } from './choreography'
import { assignSites, shotFor, siteFraction, turnsOf } from './sites'
import { shots, SITES, tourPath } from './townPlan'

const site = (x: number, z: number): TownSite => ({ at: [x, z], stop: { at: [x, z], heading: 0 } })
const four = [site(0, 0), site(1, 0), site(2, 0), site(3, 0)]

describe('assignSites', () => {
  it('deals the sites round robin in module order', () => {
    expect(assignSites(['a', 'b'], four)).toEqual({
      a: [four[0], four[2]],
      b: [four[1], four[3]],
    })
  })

  it('gives a single module every site', () => {
    expect(assignSites(['a'], four)).toEqual({ a: four })
  })

  it('leaves the modules beyond the number of sites with none', () => {
    const assigned = assignSites(['a', 'b', 'c'], four.slice(0, 2))
    expect(assigned).toEqual({ a: [four[0]], b: [four[1]], c: [] })
  })

  it('gives every module a list even without sites', () => {
    expect(assignSites(['a', 'b'], [])).toEqual({ a: [], b: [] })
  })

  it('spreads two modules over the town', () => {
    const { a, b } = assignSites(['a', 'b'], SITES)
    expect(a.length + b.length).toBe(SITES.length)
    expect(Math.abs(a.length - b.length)).toBeLessThanOrEqual(1)
  })
})

describe('siteFraction', () => {
  it.each(SITES.map((each, index) => [index, each] as const))(
    'puts the vehicle onto the stop of site %i',
    (_, each) => {
      expect(vehiclePose(tourPath, siteFraction(each), WHEELBASE)).toEqual(each.stop)
    },
  )

  it('rises along the sites, so a module stops at its sites in order', () => {
    const fractions = SITES.map(siteFraction)
    for (let i = 1; i < fractions.length; i++) {
      expect(fractions[i]).toBeGreaterThan(fractions[i - 1])
    }
    expect(fractions[0]).toBeGreaterThan(0)
    expect(fractions[fractions.length - 1]).toBeLessThan(1)
  })
})

describe('shotFor', () => {
  it('looks at the centre of the sites at the given zoom', () => {
    const shot = shotFor([site(0, 0), site(10, 4)], 2.2)
    expect(shot.at[0]).toBe(5)
    expect(shot.at[2]).toBe(2)
    expect(shot.at[1]).toBeGreaterThan(0)
    expect(shot.zoom).toBe(2.2)
  })

  it('looks at one site itself', () => {
    const shot = shotFor([site(-8, 3)], 1.6)
    expect([shot.at[0], shot.at[2]]).toEqual([-8, 3])
  })

  it('shows the town without sites', () => {
    expect(shotFor([], 2.2)).toEqual(shots.town)
  })
})

describe('turnsOf', () => {
  const modulesOf = (keys: string[]) =>
    Object.entries(assignSites(keys, SITES)).map(([key, sites]) => ({ key, sites, done: true }))

  it('sends only the modules whose step is done, and none without a vehicle', () => {
    const [a, b] = modulesOf(['a', 'b'])
    expect(turnsOf([a, { ...b, done: false }], true).map(({ module }) => module)).toEqual(['a'])
    expect(turnsOf([a, b], false)).toEqual([])
  })

  // A module's parts read `state.site` as an index into their own `sites`.
  it.each([[['a']], [['a', 'b']]])(
    'names the site whose stop the vehicle stands at, with modules %j',
    (keys) => {
      const modules = modulesOf(keys)
      const turns = turnsOf(modules, true)
      const length = pathLength(tourPath)
      const cycle = cycleSeconds(turns, length)
      const visits = new Set<string>()
      for (let time = 0; time < cycle; time += 0.05) {
        const frame = tourFrame(turns, length, time)
        if (frame.site === null) continue
        const own = modules.find(({ key }) => key === frame.module)!.sites
        const stands = vehiclePose(tourPath, frame.along, WHEELBASE)
        expect(stands.at[0]).toBeCloseTo(own[frame.site].stop.at[0])
        expect(stands.at[1]).toBeCloseTo(own[frame.site].stop.at[1])
        visits.add(`${frame.module}:${frame.site}`)
      }
      expect(visits.size).toBe(SITES.length)
    },
  )
})
