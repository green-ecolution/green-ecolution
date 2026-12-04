import { describe, expect, it } from 'vitest'
import {
  cycleSeconds,
  DEPOT_SECONDS,
  DRIVE_SPEED,
  firstDepartures,
  siteDue,
  STOP_SECONDS,
  tourFrame,
  type TourFrame,
  type Turn,
} from './choreography'

const LENGTH = 160
const DRIVE_SECONDS = LENGTH / DRIVE_SPEED
const idle: TourFrame = { module: null, along: 0, site: null, work: 0 }

const one: Turn = { module: 'a', stops: [0.25, 0.5, 0.75] }
const two: Turn[] = [one, { module: 'b', stops: [0.4] }]

const turnSeconds = ({ stops }: Turn) => DEPOT_SECONDS + DRIVE_SECONDS + stops.length * STOP_SECONDS

/** When the vehicle arrives at a stop of its turn, counted from the start of the turn. */
const arrival = (turn: Turn, index: number) =>
  DEPOT_SECONDS + turn.stops[index] * DRIVE_SECONDS + index * STOP_SECONDS

const STEP = 0.01

function sample(turns: readonly Turn[], from: number, to: number): TourFrame[] {
  const frames: TourFrame[] = []
  for (let time = from; time < to; time += STEP) frames.push(tourFrame(turns, LENGTH, time))
  return frames
}

describe('tourFrame', () => {
  it('stands still without turns', () => {
    expect(tourFrame([], LENGTH, 12)).toEqual(idle)
  })

  it('skips modules without stops', () => {
    expect(tourFrame([{ module: 'x', stops: [] }], LENGTH, 12)).toEqual(idle)
    const frames = sample([{ module: 'x', stops: [] }, ...two], 0, turnSeconds(one))
    expect(frames.every((frame) => frame.module === 'a')).toBe(true)
  })

  it('parks at the depot first', () => {
    expect(tourFrame([one], LENGTH, 0)).toEqual({ module: 'a', along: 0, site: null, work: 0 })
    expect(tourFrame([one], LENGTH, DEPOT_SECONDS - 0.1).along).toBe(0)
  })

  it('drives at a constant speed', () => {
    const along = (seconds: number) => tourFrame([one], LENGTH, DEPOT_SECONDS + seconds).along
    expect(along(1)).toBeCloseTo(DRIVE_SPEED / LENGTH)
    expect(along(2)).toBeCloseTo((2 * DRIVE_SPEED) / LENGTH)
  })

  it('holds at every stop while the work goes from 0 to 1', () => {
    one.stops.forEach((stop, index) => {
      const start = arrival(one, index)
      const at = (share: number) => tourFrame([one], LENGTH, start + share * STOP_SECONDS)
      expect(at(0.01)).toMatchObject({ module: 'a', site: index })
      expect(at(0.01).along).toBeCloseTo(stop)
      expect(at(0.5).along).toBeCloseTo(stop)
      expect(at(0.5).work).toBeCloseTo(0.5)
      expect(at(0.999).work).toBeCloseTo(1, 2)
    })
  })

  it('does not work while it drives', () => {
    const frame = tourFrame([one], LENGTH, arrival(one, 0) + STOP_SECONDS + 1)
    expect(frame.site).toBeNull()
    expect(frame.work).toBe(0)
  })

  it('never goes back within a turn and comes home at the end', () => {
    const frames = sample([one], 0, turnSeconds(one))
    for (let i = 1; i < frames.length; i++) {
      expect(frames[i].along).toBeGreaterThanOrEqual(frames[i - 1].along)
    }
    expect(tourFrame([one], LENGTH, turnSeconds(one) - 0.001).along).toBeCloseTo(1, 3)
  })

  it('finishes the work before it moves on', () => {
    const frames = sample([one], 0, turnSeconds(one))
    let left = 0
    for (let i = 1; i < frames.length; i++) {
      if (frames[i - 1].site !== null && frames[i].site === null) {
        expect(frames[i - 1].work).toBeGreaterThan(1 - (2 * STEP) / STOP_SECONDS)
        left++
      }
    }
    expect(left).toBe(one.stops.length)
  })

  it('sends two vehicles one after the other', () => {
    const frames = sample(two, 0, turnSeconds(two[0]) + turnSeconds(two[1]))
    const tolerance = (2 * STEP * DRIVE_SPEED) / LENGTH
    let handovers = 0
    for (let i = 1; i < frames.length; i++) {
      if (frames[i].module !== frames[i - 1].module) {
        expect(frames[i - 1].along).toBeGreaterThan(1 - tolerance)
        expect(frames[i].along).toBe(0)
        handovers++
      }
    }
    expect(handovers).toBe(1)
    expect(frames[0].module).toBe('a')
    expect(frames[frames.length - 1].module).toBe('b')
  })

  it('gives the second vehicle its own stops', () => {
    const second = two[1]
    const frame = tourFrame(two, LENGTH, turnSeconds(one) + arrival(second, 0) + 1)
    expect(frame).toMatchObject({ module: 'b', site: 0 })
    expect(frame.along).toBeCloseTo(0.4)
  })

  it('repeats the whole cycle', () => {
    const cycle = turnSeconds(two[0]) + turnSeconds(two[1])
    for (const time of [0.5, 7, 19.3, 31]) {
      const first = tourFrame(two, LENGTH, time)
      const again = tourFrame(two, LENGTH, time + 2 * cycle)
      expect(again.module).toBe(first.module)
      expect(again.site).toBe(first.site)
      expect(again.along).toBeCloseTo(first.along)
      expect(again.work).toBeCloseTo(first.work)
    }
  })
})

describe('cycleSeconds', () => {
  it('adds up the turns that have stops', () => {
    expect(cycleSeconds(two, LENGTH)).toBeCloseTo(turnSeconds(two[0]) + turnSeconds(two[1]))
    expect(cycleSeconds([{ module: 'x', stops: [] }, one], LENGTH)).toBeCloseTo(turnSeconds(one))
  })

  it('is 0 without a turn', () => {
    expect(cycleSeconds([], LENGTH)).toBe(0)
  })
})

describe('firstDepartures', () => {
  it('names when the vehicle leaves each of its stops in the first round', () => {
    const departures = firstDepartures(two, LENGTH, 'a')
    expect(departures).toHaveLength(3)
    departures.forEach((seconds, index) => {
      expect(seconds).toBeCloseTo(arrival(one, index) + STOP_SECONDS)
      expect(tourFrame(two, LENGTH, seconds - 0.01)).toMatchObject({ module: 'a', site: index })
      expect(tourFrame(two, LENGTH, seconds + 0.01).site).toBeNull()
    })
  })

  it('counts the turns before the module', () => {
    const [seconds] = firstDepartures(two, LENGTH, 'b')
    expect(seconds).toBeCloseTo(turnSeconds(one) + arrival(two[1], 0) + STOP_SECONDS)
  })

  it('is empty for a module without a turn', () => {
    expect(firstDepartures(two, LENGTH, 'c')).toEqual([])
  })
})

describe('siteDue', () => {
  const cycle = cycleSeconds(two, LENGTH)
  const departures = firstDepartures(two, LENGTH, 'a')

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

  it('takes over from the first real visit without a jump', () => {
    // The vehicle marks a site served on every frame of its stop, as the scene does.
    const dueAt = (until: number) => {
      const served: (number | undefined)[] = []
      for (let time = 0; time <= until; time += STEP) {
        const frame = tourFrame(two, LENGTH, time)
        if (frame.module === 'a' && frame.site !== null) served[frame.site] = time
      }
      return siteDue(served, departures, 3, until, cycle)
    }
    const edges = departures.flatMap((left) => [left - STOP_SECONDS, left])
    for (let time = 0.3; time < cycle; time += 1.7) {
      if (edges.some((edge) => Math.abs(edge - time) < 0.1)) continue
      const first = dueAt(time)
      const later = dueAt(time + cycle)
      first.forEach((due, site) => expect(due).toBeCloseTo(later[site], 2))
    }
  })
})
