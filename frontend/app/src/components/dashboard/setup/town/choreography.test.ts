import { describe, expect, it } from 'vitest'
import { pathLength } from '@green-ecolution/module-kit/components/town/path'
import type { TownPlaceKind } from '@green-ecolution/module-kit/components/town/types'
import {
  DEPOT_REACH,
  DRIVE_SPEED,
  firstDepartures,
  MAX_OUT,
  restingFrame,
  RING_GAP,
  siteDue,
  STOP_SECONDS,
  tourFrames,
  tourSchedule,
  writeFrame,
  type Turn,
  type VehicleFrame,
} from './choreography'
import { dealGround, turnsOf } from './sites'
import { tourPath } from './townPlan'

const LENGTH = 160
const DRIVE_SECONDS = LENGTH / DRIVE_SPEED

// The schedule as it was before several vehicles could drive at once: one turn after another,
// each a pause at the depot, the whole tour at one speed and a hold at every stop.
interface FixtureFrame {
  module: string | null
  along: number
  site: number | null
  work: number
  pausing: boolean
}

function fixtureFrame(
  turns: readonly { module: string; stops: readonly number[] }[],
  pause: number,
  time: number,
): FixtureFrame {
  const active = turns.filter(({ stops }) => stops.length > 0)
  const durations = active.map(({ stops }) => pause + DRIVE_SECONDS + stops.length * STOP_SECONDS)
  const cycle = durations.reduce((sum, seconds) => sum + seconds, 0)
  let left = ((time % cycle) + cycle) % cycle
  for (const [index, { module, stops }] of active.entries()) {
    if (left >= durations[index]) {
      left -= durations[index]
      continue
    }
    if (left < pause) return { module, along: 0, site: null, work: 0, pausing: true }
    left -= pause
    let from = 0
    for (const [site, stop] of stops.entries()) {
      const leg = (stop - from) * DRIVE_SECONDS
      if (left < leg) {
        return { module, along: from + left / DRIVE_SECONDS, site: null, work: 0, pausing: false }
      }
      left -= leg
      if (left <= STOP_SECONDS) {
        return { module, along: stop, site, work: left / STOP_SECONDS, pausing: false }
      }
      left -= STOP_SECONDS
      from = stop
    }
    return {
      module,
      along: Math.min(1, from + left / DRIVE_SECONDS),
      site: null,
      work: 0,
      pausing: false,
    }
  }
  return { module: null, along: 0, site: null, work: 0, pausing: true }
}

const whole = (module: string, stops: readonly number[], seconds = 1): Turn => ({
  module,
  stops,
  from: 0,
  to: 1,
  leave: seconds,
  enter: seconds,
})

// Close to what the depot gives: joining a little up the depot road, leaving it a little before
// its end, and the seconds of a manoeuvre out of and into a bay or the hall.
const realistic = (index: number, stops: readonly number[]): Turn => ({
  module: `m${index}`,
  stops,
  from: index < 2 ? 0.09 : 0.088,
  to: index < 2 ? 0.92 : 0.929,
  leave: index < 2 ? 3.3 : 5.1,
  enter: index < 2 ? 8.5 : 5.8,
})

const isOut = (turn: Turn, frame: VehicleFrame) =>
  frame.along !== null || frame.sinceStart < turn.leave || frame.sinceReturn < turn.enter

// Leaving its berth or on the tour short of `DEPOT_REACH`.
const outbound = (turn: Turn, frame: VehicleFrame) =>
  frame.sinceStart < turn.leave || (frame.along !== null && frame.along * LENGTH < DEPOT_REACH)
const inbound = (turn: Turn, frame: VehicleFrame) =>
  frame.sinceReturn < turn.enter ||
  (frame.along !== null && frame.along * LENGTH > LENGTH - DEPOT_REACH)

function framesOver(turns: readonly Turn[], from: number, to: number, step: number) {
  const samples: { time: number; frames: VehicleFrame[] }[] = []
  const plan = tourSchedule(turns, LENGTH)
  for (let time = from; time < to; time += step) {
    samples.push({
      time,
      frames: turns.map((_, index) => writeFrame(plan, index, time, restingFrame())),
    })
  }
  return samples
}

describe('tourSchedule with one or two turns', () => {
  const cases: [string, Turn[]][] = [
    ['one turn', [whole('a', [0.25, 0.5, 0.75])]],
    ['two turns', [whole('a', [0.25, 0.5, 0.75]), whole('b', [0.4])]],
  ]

  it.each(cases)(
    'keeps the old schedule for %s, with the manoeuvres as the depot pause',
    (_, turns) => {
      const pause = turns[0].leave + turns[0].enter
      const { cycle } = tourSchedule(turns, LENGTH)
      for (let time = 0.013; time < 2 * cycle; time += 0.1) {
        const old = fixtureFrame(turns, pause, time)
        const frames = tourFrames(turns, LENGTH, time)
        for (const { module } of turns) {
          const frame = frames[module]
          if (old.pausing || old.module !== module) {
            expect(frame.along).toBeNull()
            continue
          }
          expect(frame.along).toBeCloseTo(old.along, 6)
          expect(frame.site).toBe(old.site)
          expect(frame.work).toBeCloseTo(old.work, 6)
        }
      }
    },
  )

  it('has one vehicle out at a time', () => {
    const turns = [realistic(0, [0.3, 0.6]), realistic(1, [0.4, 0.7])]
    const { cycle } = tourSchedule(turns, LENGTH)
    for (const { frames } of framesOver(turns, 0, 2 * cycle, 0.25)) {
      expect(
        frames.filter((frame, index) => isOut(turns[index], frame)).length,
      ).toBeLessThanOrEqual(1)
    }
  })
})

describe.each([3, 5, 8])('tourSchedule with %i turns', (count) => {
  const turns = Array.from({ length: count }, (_, index) =>
    index === 2
      ? realistic(index, [])
      : realistic(index, [0.2 + 0.05 * index, 0.55 + 0.04 * index]),
  )
  const plan = tourSchedule(turns, LENGTH)
  const samples = framesOver(turns, 0, 2 * plan.cycle, 0.25)

  it('has at most MAX_OUT vehicles out', () => {
    for (const { frames } of samples) {
      expect(
        frames.filter((frame, index) => isOut(turns[index], frame)).length,
      ).toBeLessThanOrEqual(MAX_OUT)
    }
  })

  it('never has one leaving the depot while another comes back, nor two coming back', () => {
    for (const { frames } of samples) {
      const out = frames.filter((frame, index) => outbound(turns[index], frame)).length
      const back = frames.filter((frame, index) => inbound(turns[index], frame)).length
      expect(back).toBeLessThanOrEqual(1)
      if (back > 0) expect(out).toBe(0)
    }
  })

  it('keeps the ring gap between any two on the tour, holding ones included', () => {
    for (const { frames } of samples) {
      const on = frames.flatMap(({ along }) => (along === null ? [] : [along * LENGTH]))
      for (const [index, at] of on.entries()) {
        for (const other of on.slice(index + 1)) {
          expect(Math.abs(at - other)).toBeGreaterThanOrEqual(RING_GAP - 1e-6)
        }
      }
    }
  })

  it('serves every stop once per cycle', () => {
    const steps = Math.round(plan.cycle / 0.05)
    const step = plan.cycle / steps
    const begun = turns.map((turn) => turn.stops.map(() => 0))
    const before = turns.map((_, index) =>
      writeFrame(plan, index, plan.cycle - step, restingFrame()),
    )
    for (let i = 0; i < steps; i++) {
      const time = plan.cycle + i * step
      turns.forEach((_, index) => {
        const frame = writeFrame(plan, index, time, restingFrame())
        if (frame.site !== null && frame.site !== before[index].site) begun[index][frame.site]++
        before[index] = frame
      })
    }
    turns.forEach((turn, index) => expect(begun[index]).toEqual(turn.stops.map(() => 1)))
  })

  it('takes a turn without stops round the tour without holding', () => {
    const index = 2
    const alongs = samples.flatMap(({ frames }) =>
      frames[index].along === null ? [] : [frames[index]],
    )
    expect(alongs.length).toBeGreaterThan(0)
    expect(alongs.every(({ site }) => site === null)).toBe(true)
    const values = alongs.map(({ along }) => along ?? 0)
    expect(Math.min(...values)).toBeLessThan(turns[index].from + 0.05)
    expect(Math.max(...values)).toBeGreaterThan(turns[index].to - 0.05)
    expect(Math.max(...alongs.map(({ work }) => work))).toBeGreaterThan(0.9)
  })

  it('is periodic', () => {
    for (const time of [3.3, 17.1, 40.7]) {
      const once = tourFrames(turns, LENGTH, time + plan.cycle)
      const twice = tourFrames(turns, LENGTH, time + 2 * plan.cycle)
      for (const { module } of turns) {
        const [a, b] = [once[module], twice[module]]
        expect(a.site).toBe(b.site)
        expect(a.along === null).toBe(b.along === null)
        expect(a.along ?? 0).toBeCloseTo(b.along ?? 0, 6)
        expect(a.work).toBeCloseTo(b.work, 6)
        expect(a.sinceStart).toBeCloseTo(b.sinceStart, 6)
      }
    }
  })
})

describe('a vehicle without stops in the town as dealt', () => {
  const Truck = () => null
  const places: TownPlaceKind[] = ['kerb', 'kerb', 'line']
  const shapes = places.map((place, index) => ({ key: `m${index}`, place }))
  const ground = dealGround(shapes)
  const turns = turnsOf(
    shapes.map(({ key }) => ({ ...ground[key], key, done: true, parts: { Truck } })),
    true,
  )
  const length = pathLength(tourPath)
  const plan = tourSchedule(turns, length)
  const index = 2
  const STEP = 0.25

  it('waits short of the junction, so the test covers the wait', () => {
    expect(turns[index].stops).toEqual([])
    expect(plan.waits[index]).toBeGreaterThan(0)
  })

  it('reports its work steadily over the whole lap, the wait included', () => {
    const most = STEP / plan.tours[index] + 1e-6
    const frame = restingFrame()
    let previous: number | null = null
    let highest = 0
    for (let time = 0; time < 2 * plan.cycle; time += STEP) {
      writeFrame(plan, index, time, frame)
      if (frame.along === null) {
        previous = null
        continue
      }
      if (previous !== null) {
        expect(frame.work).toBeGreaterThanOrEqual(previous)
        expect(frame.work - previous).toBeLessThanOrEqual(most)
      }
      previous = frame.work
      highest = Math.max(highest, frame.work)
    }
    expect(highest).toBeGreaterThan(0.9)
  })
})

describe('tourSchedule with bay and hall vehicles', () => {
  const housed = (index: number): Turn => ({
    ...realistic(index, [0.2 + 0.05 * index, 0.55 + 0.04 * index]),
    berth: index < 2 ? 'bay' : 'hall',
    enterApart: index < 2 ? 5 : 0,
    leaveApart: index < 2 ? 2 : 0,
  })

  it.each([3, 5, 8])(
    'lets %i overlap in the depot only while a bay vehicle is down the depot',
    (count) => {
      const turns = Array.from({ length: count }, (_, index) => housed(index))
      const plan = tourSchedule(turns, LENGTH)
      for (const { frames } of framesOver(turns, 0, 2 * plan.cycle, 0.05)) {
        const back = frames.flatMap((frame, index) => (inbound(turns[index], frame) ? [index] : []))
        const out = frames.flatMap((frame, index) => (outbound(turns[index], frame) ? [index] : []))
        expect(back.length).toBeLessThanOrEqual(1)
        if (back.length === 0 || out.length === 0) continue
        const [home] = back
        const homing = turns[home]
        for (const leaving of out) {
          const turn = turns[leaving]
          const left = homing.enter - frames[home].sinceReturn
          if (homing.berth === 'bay' && turn.berth === 'hall') {
            expect(left).toBeLessThanOrEqual((homing.enterApart ?? 0) + 1e-6)
          } else {
            expect(homing.berth).toBe('hall')
            expect(turn.berth).toBe('bay')
            expect(left + frames[leaving].sinceStart).toBeLessThanOrEqual(
              (turn.leaveApart ?? 0) + 1e-6,
            )
          }
        }
      }
    },
  )

  it('is shorter for it', () => {
    const housedTurns = Array.from({ length: 8 }, (_, index) => housed(index))
    const plain = housedTurns.map(({ berth: _, enterApart: __, leaveApart: ___, ...turn }) => turn)

    expect(tourSchedule(housedTurns, LENGTH).cycle).toBeLessThan(tourSchedule(plain, LENGTH).cycle)
  })
})

describe('the cycle', () => {
  const eight = Array.from({ length: 8 }, (_, index) => realistic(index, [0.3, 0.7]))

  it('fits eight turns of two stops each into 130 s, shorter than one after another', () => {
    const { cycle } = tourSchedule(eight, 163)
    const sequential = eight.reduce(
      (sum, turn) =>
        sum +
        turn.leave +
        turn.enter +
        ((turn.to - turn.from) * 163) / DRIVE_SPEED +
        2 * STOP_SECONDS,
      0,
    )
    expect(cycle).toBeLessThanOrEqual(130)
    expect(cycle).toBeLessThan(sequential)
  })

  it('is finite and positive without turns and with a single turn without stops', () => {
    for (const turns of [
      [],
      [realistic(0, [])],
      [{ ...realistic(0, []), leave: 0, enter: 0, to: 0.09 }],
    ]) {
      const { cycle } = tourSchedule(turns, LENGTH)
      expect(Number.isFinite(cycle)).toBe(true)
      expect(cycle).toBeGreaterThan(0)
    }
    expect(tourSchedule([], 0).cycle).toBeGreaterThan(0)
  })

  it('keeps every vehicle home before its first leave', () => {
    const turns = Array.from({ length: 5 }, (_, index) => realistic(index, [0.4]))
    const frames = tourFrames(turns, LENGTH, 0)
    for (const turn of turns) {
      expect(frames[turn.module].along).toBeNull()
      expect(frames[turn.module].sinceStart).toBe(Infinity)
    }
  })

  it('never throws for a turn that does not exist or a time that is not a number', () => {
    const plan = tourSchedule([realistic(0, [0.4])], LENGTH)
    expect(writeFrame(plan, 3, 10, restingFrame()).along).toBeNull()
    expect(writeFrame(plan, 0, Number.NaN, restingFrame()).along).toBeNull()
  })

  it('names equal turns solved again after another lineup with the same key', () => {
    const lineup = () => Array.from({ length: 3 }, (_, index) => realistic(index, [0.4, 0.6]))
    const first = tourSchedule(lineup(), LENGTH)
    const other = tourSchedule([realistic(0, [0.5])], LENGTH)
    const again = tourSchedule(lineup(), LENGTH)

    expect(again).not.toBe(first)
    expect(again.key).toBe(first.key)
    expect(other.key).not.toBe(first.key)
  })
})

describe('siteDue', () => {
  const two = [realistic(0, [0.25, 0.5, 0.75]), realistic(1, [0.4])]
  const plan = tourSchedule(two, LENGTH)
  const departures = firstDepartures(plan, 0)
  const cycle = plan.cycle

  it('leaves every site due without a vehicle on the tour', () => {
    expect(siteDue([], [], 3, 50, cycle)).toEqual([1, 1, 1])
  })

  it('opens a running tour as if it had always run', () => {
    const due = siteDue([], departures, 3, 0, cycle)
    expect(due[0]).toBeGreaterThan(due[1])
    expect(due[1]).toBeGreaterThan(due[2])
    for (const value of due) {
      expect(value).toBeGreaterThan(0)
      expect(value).toBeLessThan(1)
    }
  })

  it('counts from the real visit once there is one', () => {
    expect(siteDue([10], departures, 1, 10 + cycle / 4, cycle)[0]).toBeCloseTo(0.25)
    expect(siteDue([10], departures, 1, 10 + 2 * cycle, cycle)[0]).toBe(1)
  })

  it.each([2, 5])('takes over from the first real visit without a jump with %i turns', (count) => {
    const turns = Array.from({ length: count }, (_, index) =>
      realistic(index, index === 1 ? [0.25, 0.5, 0.75] : [0.45]),
    )
    const schedule = tourSchedule(turns, LENGTH)
    const firsts = firstDepartures(schedule, 1)
    const dueAt = (until: number) => {
      const served: (number | undefined)[] = []
      const frame = restingFrame()
      for (let time = 0; time <= until; time += 0.01) {
        writeFrame(schedule, 1, time, frame)
        if (frame.site !== null) served[frame.site] = time
      }
      return siteDue(served, firsts, 3, until, schedule.cycle)
    }
    const edges = firsts.flatMap((left) =>
      [left - STOP_SECONDS, left].map((t) => t % schedule.cycle),
    )
    for (let time = 0.3; time < schedule.cycle; time += 3.7) {
      if (edges.some((edge) => Math.abs(edge - time) < 0.1)) continue
      const first = dueAt(time)
      const later = dueAt(time + schedule.cycle)
      first.forEach((due, site) => expect(due).toBeCloseTo(later[site], 2))
    }
  })
})
