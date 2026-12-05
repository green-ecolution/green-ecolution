import { describe, expect, it } from 'vitest'
import {
  fractionNear,
  pathLength,
  vehiclePose,
} from '@green-ecolution/module-kit/components/town/path'
import type { TownPlaceKind, TownSite } from '@green-ecolution/module-kit/components/town/types'
import { WHEELBASE } from '@green-ecolution/module-kit/components/town/VehicleBase'
import { scheduleKey, siteDue, tourFrames, tourSchedule } from './choreography'
import { bayLayout, berthPaths } from './parking'
import {
  dealGround,
  LONE_MODULE_SITES,
  servedAt,
  shotFor,
  siteFraction,
  SITES_PER_MODULE,
  stopCount,
  turnsOf,
  type ServedLog,
} from './sites'
import { parkingBays, PLOTS, POSTS, shots, SITES, tourPath } from './townPlan'

const site = (x: number, z: number): TownSite => ({
  at: [x, z],
  gutter: [x, z],
  stop: { at: [x, z], heading: 0 },
})

const of = (place: TownPlaceKind, ...keys: string[]) => keys.map((key) => ({ key, place }))
const keysOf = (count: number, prefix = 'm') =>
  Array.from({ length: count }, (_, index) => `${prefix}${index}`)
const indexesOf = (sites: readonly TownSite[]) => sites.map((each) => SITES.indexOf(each))

describe('dealGround', () => {
  it('deals two kerb modules the eight sites of the town as it was, taking turns', () => {
    const { a, b } = dealGround(of('kerb', 'a', 'b'))
    expect(indexesOf(a.sites)).toEqual([0, 4, 8, 12])
    expect(indexesOf(b.sites)).toEqual([2, 6, 10, 14])
  })

  it('gives a single kerb module the eight sites of the town as it was', () => {
    expect(indexesOf(dealGround(of('kerb', 'a')).a.sites)).toEqual([0, 2, 4, 6, 8, 10, 12, 14])
  })

  it('gives a kerb module next to a plot and a line module still eight sites', () => {
    const ground = dealGround([
      { key: 'p', place: 'plot' },
      { key: 'a', place: 'kerb' },
      { key: 'l', place: 'line' },
    ])
    expect(indexesOf(ground.a.sites)).toEqual([0, 2, 4, 6, 8, 10, 12, 14])
  })

  it('gives five kerb modules three sites each, spread over the town', () => {
    const ground = dealGround(of('kerb', ...keysOf(5)))
    const dealt = keysOf(5).map((key) => indexesOf(ground[key].sites))
    for (const indexes of dealt) expect(indexes).toHaveLength(3)
    expect(dealt.flat().sort((a, b) => a - b)).toEqual(
      Array.from({ length: 15 }, (_, j) => Math.floor((j * SITES.length) / 15)),
    )
  })

  it('gives sixteen kerb modules one site each', () => {
    const ground = dealGround(of('kerb', ...keysOf(16)))
    keysOf(16).forEach((key, index) => expect(ground[key].sites).toEqual([SITES[index]]))
  })

  it('leaves a seventeenth kerb module without a site', () => {
    const ground = dealGround(of('kerb', ...keysOf(17)))
    expect(ground.m16.sites).toEqual([])
    keysOf(16).forEach((key) => expect(ground[key].sites).toHaveLength(1))
  })

  it.each(Array.from({ length: 17 }, (_, index) => index + 1))(
    'deals each of %i kerb modules its sites in tour order, within the bound, none twice',
    (count) => {
      const ground = dealGround(of('kerb', ...keysOf(count)))
      const bound = count === 1 ? LONE_MODULE_SITES : SITES_PER_MODULE
      const all = keysOf(count).flatMap((key) => {
        const indexes = indexesOf(ground[key].sites)
        expect(indexes.length).toBeLessThanOrEqual(bound)
        expect(indexes).toEqual([...indexes].sort((a, b) => a - b))
        return indexes
      })
      expect(new Set(all).size).toBe(all.length)
      expect(all).not.toContain(-1)
    },
  )

  it('gives a kerb module neither a plot nor a line', () => {
    expect(dealGround(of('kerb', 'a')).a).toMatchObject({ plot: null, line: null })
  })

  it('deals the plots in order and none to a fifth plot module', () => {
    const ground = dealGround(of('plot', ...keysOf(5)))
    expect(keysOf(5).map((key) => ground[key].plot)).toEqual([...PLOTS, null])
    for (const key of keysOf(5)) expect(ground[key]).toMatchObject({ sites: [], line: null })
  })

  it('lets two line modules share the posts and drive the same road', () => {
    const { a, b } = dealGround(of('line', 'a', 'b'))
    expect(a.line?.posts).toEqual(POSTS.filter((_, index) => index % 2 === 0))
    expect(b.line?.posts).toEqual(POSTS.filter((_, index) => index % 2 === 1))
    expect(a.line?.path).toBe(tourPath)
    expect(b.line?.path).toBe(tourPath)
    for (const each of [a, b]) expect(each).toMatchObject({ sites: [], plot: null })
  })

  it('keeps the rule of every kind in a mixed list', () => {
    const ground = dealGround([
      { key: 'a', place: 'kerb' },
      { key: 'p', place: 'plot' },
      { key: 'l', place: 'line' },
      { key: 'b', place: 'kerb' },
      { key: 'q', place: 'plot' },
    ])
    const kerbs = dealGround(of('kerb', 'a', 'b'))
    expect(ground.a).toEqual(kerbs.a)
    expect(ground.b).toEqual(kerbs.b)
    expect(ground.p).toEqual({ sites: [], plot: PLOTS[0], line: null })
    expect(ground.q).toEqual({ sites: [], plot: PLOTS[1], line: null })
    expect(ground.l).toEqual({ sites: [], plot: null, line: { path: tourPath, posts: POSTS } })
  })

  it('deals nothing without modules', () => {
    expect(dealGround([])).toEqual({})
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

describe('servedAt', () => {
  const sitesOf = () => dealGround([{ key: 'k', place: 'kerb' }]).k.sites

  it('keeps the served times and what is due when the same sites arrive in a new array', () => {
    const log: ServedLog = { sites: sitesOf(), served: [] }
    servedAt(log, log.sites)[1] = 40
    const departures = [10, 20, 30, 50]
    const due = siteDue(log.served, departures, log.sites.length, 45, 100)

    const again = sitesOf()
    expect(again).not.toBe(log.sites)
    expect(servedAt(log, again)).toEqual([undefined, 40])
    expect(siteDue(log.served, departures, again.length, 45, 100)).toEqual(due)
  })

  it('forgets the served times once the sites change', () => {
    const log: ServedLog = { sites: sitesOf(), served: [] }
    servedAt(log, log.sites)[0] = 12
    const moved = log.sites.map((site) => ({ ...site, at: [site.at[0] + 1, site.at[1]] as const }))

    expect(servedAt(log, moved)).toEqual([])
    expect(servedAt(log, moved.slice(1))).toEqual([])
  })
})

describe('turnsOf', () => {
  const Truck = () => null
  const modulesOf = (keys: string[]) =>
    Object.entries(dealGround(of('kerb', ...keys))).map(([key, ground]) => ({
      ...ground,
      key,
      done: true,
      parts: { Truck },
    }))
  const length = pathLength(tourPath)

  it('sends only the modules whose step is done, and none without a vehicle', () => {
    const [a, b] = modulesOf(['a', 'b'])
    expect(turnsOf([a, { ...b, done: false }], true).map(({ module }) => module)).toEqual(['a'])
    expect(turnsOf([a, b], false)).toEqual([])
  })

  it('gives a module that brings no vehicle of its own no turn', () => {
    const [a, b] = modulesOf(['a', 'b'])
    expect(turnsOf([{ ...a, parts: {} }, b], true).map(({ module }) => module)).toEqual(['b'])
  })

  it('gives a kerb module dealt no site no turn', () => {
    const [a] = modulesOf(['a'])
    const surplus = { ...a, key: 'z', sites: [] }
    expect(turnsOf([a, surplus], true).map(({ module }) => module)).toEqual(['a'])
  })

  it('counts one stop per site, one for a plot and none for a line', () => {
    const ground = dealGround([
      { key: 'k', place: 'kerb' },
      { key: 'p', place: 'plot' },
      { key: 'l', place: 'line' },
    ])
    const modules = ['k', 'p', 'l'].map((key) => ({
      ...ground[key],
      key,
      done: true,
      parts: { Truck },
    }))
    const turns = turnsOf(modules, true)

    expect(modules.map(stopCount)).toEqual([ground.k.sites.length, 1, 0])
    expect(turns.map(({ stops }) => stops.length)).toEqual(modules.map(stopCount))
  })

  it.each([
    [3, [...parkingBays]],
    [4, [...bayLayout(4), 'hall' as const, 'hall' as const]],
  ])(
    'takes the times and the ends of the tour from the berth each of %i vehicles lives in',
    (count, berths) => {
      const keys = ['a', 'b', 'c', 'd'].slice(0, count)
      const turns = turnsOf(modulesOf(keys), true)
      turns.forEach((turn, index) => {
        const berth = berths[index]
        const paths = berthPaths(berth)
        expect(turn).toMatchObject({
          from: paths.from,
          to: paths.to,
          leave: paths.leave.seconds,
          enter: paths.enter.seconds,
          berth: berth === 'hall' ? 'hall' : 'bay',
          enterApart: paths.enterApart,
          leaveApart: paths.leaveApart,
        })
      })
    },
  )

  it('solves again when a vehicle moves to another bay with the same stops and berth kind', () => {
    const [a, b] = modulesOf(['a', 'b'])
    const ground = dealGround([{ key: 'x', place: 'plot' }])
    // A module with a vehicle whose step is open joins first: it takes bay 1 but has no turn.
    const x = { ...ground.x, key: 'x', done: false, parts: { Truck } }
    const before = turnsOf([a, b], true)
    const after = turnsOf([x, a, b], true)
    const asTheSceneKeyedThem = (turns: typeof before) =>
      turns.map(({ module, berth, stops }) => [module, berth, stops])

    expect(asTheSceneKeyedThem(after)).toEqual(asTheSceneKeyedThem(before))
    expect(after[0].leave).toBe(berthPaths(parkingBays[1]).leave.seconds)
    expect(after[0].leave).not.toBe(before[0].leave)
    expect(scheduleKey(after)).not.toBe(scheduleKey(before))

    tourSchedule(before, length)
    expect(tourSchedule(after, length).turns.map(({ leave }) => leave)).toEqual(
      after.map(({ leave }) => leave),
    )
  })

  it('hands out the same schedule again for equal turns built anew', () => {
    const first = tourSchedule(turnsOf(modulesOf(['a', 'b', 'c']), true), length)
    expect(tourSchedule(turnsOf(modulesOf(['a', 'b', 'c']), true), length)).toBe(first)
  })

  it('holds a plot module at its plot and takes a line module round without holding', () => {
    const ground = dealGround([
      { key: 'p', place: 'plot' },
      { key: 'l', place: 'line' },
    ])
    const modules = ['p', 'l'].map((key) => ({ ...ground[key], key, done: true, parts: { Truck } }))
    const [plot, line] = turnsOf(modules, true)
    const stop = ground.p.plot?.stop.at
    const stands = vehiclePose(tourPath, plot.stops[0], WHEELBASE).at

    expect(plot.stops).toHaveLength(1)
    expect(stands[0]).toBeCloseTo(stop?.[0] ?? NaN, 1)
    expect(stands[1]).toBeCloseTo(stop?.[1] ?? NaN, 1)
    expect(line.stops).toEqual([])
  })

  it('finds every site and plot between where a vehicle joins the tour and leaves it', () => {
    const ends = [...parkingBays, 'hall' as const].map(berthPaths)
    const from = Math.max(...ends.map((paths) => paths.from))
    const to = Math.min(...ends.map((paths) => paths.to))
    for (const stop of [
      ...SITES.map(siteFraction),
      ...PLOTS.map(({ stop }) => fractionNear(tourPath, stop.at)),
    ]) {
      expect(stop).toBeGreaterThan(from)
      expect(stop).toBeLessThan(to)
    }
  })

  // A module's parts read `state.site` as an index into their own `sites`.
  it.each([[['a']], [['a', 'b']], [['a', 'b', 'c', 'd', 'e']]])(
    'names the site whose stop the vehicle stands at, with modules %j',
    (keys) => {
      const modules = modulesOf(keys)
      const turns = turnsOf(modules, true)
      const { cycle } = tourSchedule(turns, length)
      const visits = new Set<string>()
      for (let time = 0; time < 2 * cycle; time += 0.05) {
        const frames = tourFrames(turns, length, time)
        for (const { key, sites } of modules) {
          const frame = frames[key]
          if (frame.site === null || frame.along === null) continue
          const stands = vehiclePose(tourPath, frame.along, WHEELBASE)
          expect(stands.at[0]).toBeCloseTo(sites[frame.site].stop.at[0])
          expect(stands.at[1]).toBeCloseTo(sites[frame.site].stop.at[1])
          visits.add(`${key}:${frame.site}`)
        }
      }
      expect(visits.size).toBe(modules.reduce((sum, { sites }) => sum + sites.length, 0))
    },
  )
})
