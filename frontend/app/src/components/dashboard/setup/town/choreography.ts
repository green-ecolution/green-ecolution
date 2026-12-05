export interface Turn {
  module: string
  /** Fractions along `tourPath`, ascending, between `from` and `to`. */
  stops: readonly number[]
  /** Where the vehicle joins the tour and where it leaves it again, as fractions along `tourPath`. */
  from: number
  to: number
  /** Seconds from the berth onto the tour, and from the tour back into the berth. */
  leave: number
  enter: number
  /** Where the vehicle lives: in the hall at the gate or in a bay further down the depot road. */
  berth?: 'hall' | 'bay'
  /**
   * Seconds at the end of `enter` and at the start of `leave` a bay vehicle spends so far down the
   * depot that a hall vehicle going in or out cannot touch it.
   */
  enterApart?: number
  leaveApart?: number
}

export interface VehicleFrame {
  /** Fraction along `tourPath` while the vehicle is on the tour, else null. */
  along: number | null
  /** Index into the turn's stops while the vehicle holds there. */
  site: number | null
  /** 0 to 1 over the hold; for a turn without stops, over the whole tour. */
  work: number
  /** Seconds since the vehicle last began to leave its berth. */
  sinceStart: number
  /** Seconds since the vehicle last left the tour for its berth. */
  sinceReturn: number
}

export const STOP_SECONDS = 4
/** Ground units per second. */
export const DRIVE_SPEED = 8
/** Vehicles out at once from three turns on; with fewer they take turns as they always did. */
export const MAX_OUT = 3
/** The least distance along the tour between two vehicles on it, a holding one included. */
export const RING_GAP = 14
/**
 * Distance along the tour from either end within which a vehicle is still on the depot road or
 * its junction. One leaving and one coming back clear each other once both are past it.
 * 28.4: their bodies on the ring touch up to 27.4 from the ends, plus one unit of margin.
 */
export const DEPOT_REACH = 28.4

/** Where a vehicle back from the tour waits while the depot is busy: just short of `DEPOT_REACH`. */
const WAIT_BACK = 2

const MIN_CYCLE = 1
const CYCLE_STEP = 0.05
const COARSE_STEP = 0.5

export interface Schedule {
  /** Equal for schedules solved from equal turns on a path of equal length. */
  key: string
  turns: readonly Turn[]
  pathLength: number
  /** Per turn, seconds from the start of the tour until the vehicle joins the tour in the first round. */
  starts: readonly number[]
  /** Per turn, seconds the vehicle waits before the depot junction on its way back. */
  waits: readonly number[]
  /** Per turn, seconds from joining the tour until leaving it, the wait included. */
  tours: readonly number[]
  /** Per turn, the stretch on the tour with its holds, in ground units. */
  legs: readonly Leg[]
  cycle: number
}

export interface Hold {
  at: number
  seconds: number
  /** Index into the turn's stops; null for the wait. */
  site: number | null
}

export interface Leg {
  from: number
  to: number
  holds: readonly Hold[]
}

const legOf = (turn: Turn, length: number, wait: number): Leg => {
  const from = turn.from * length
  const to = Math.max(turn.from, turn.to) * length
  const holds: Hold[] = turn.stops.map((stop, site) => ({
    at: stop * length,
    seconds: STOP_SECONDS,
    site,
  }))
  if (wait > 0) holds.push({ at: waitPoint(length, from, to), seconds: wait, site: null })
  // A stop and the wait at the same spot: the wait comes after the stop's work.
  holds.sort((a, b) => a.at - b.at || (a.site === null ? 1 : 0) - (b.site === null ? 1 : 0))
  return { from, to, holds }
}

const waitPoint = (length: number, from: number, to: number) =>
  Math.min(to, Math.max(from, length - DEPOT_REACH - WAIT_BACK))

const tourSecondsOf = (leg: Leg) =>
  (leg.to - leg.from) / DRIVE_SPEED + leg.holds.reduce((sum, { seconds }) => sum + seconds, 0)

const held = (leg: Leg, include: (hold: Hold) => boolean) =>
  leg.holds.reduce((sum, hold) => sum + (include(hold) ? hold.seconds : 0), 0)

// Seconds after joining until the vehicle first reaches `at`, and until it last stands there.
const arrive = (leg: Leg, at: number) =>
  (at - leg.from) / DRIVE_SPEED + held(leg, (hold) => hold.at < at)
const depart = (leg: Leg, at: number) =>
  (at - leg.from) / DRIVE_SPEED + held(leg, (hold) => hold.at <= at)

/**
 * The timing of one turn without its wait, split at the wait point: what lies before it is fixed
 * to the start, what lies after it to the moment the vehicle drives on from there.
 */
interface Timing {
  turn: Turn
  leg: Leg
  wait: number
  /** Seconds from joining until ready to drive on from the wait point, work there included. */
  toWait: number
  /** Seconds from driving on at the wait point until back in the berth. */
  home: number
  /** Seconds from joining until past `DEPOT_REACH` on the way out. */
  outward: number
}

function timingOf(turn: Turn, length: number): Timing {
  const leg = legOf(turn, length, 0)
  const wait = waitPoint(length, leg.from, leg.to)
  const toWait = depart(leg, wait)
  return {
    turn,
    leg,
    wait,
    toWait,
    home: tourSecondsOf(leg) - toWait + turn.enter,
    outward: depart(leg, Math.min(leg.to, Math.max(leg.from, DEPOT_REACH))),
  }
}

// Holds at the wait point or after it, as seen from driving on there.
const tailArrive = (t: Timing, at: number) =>
  (at - t.wait) / DRIVE_SPEED + held(t.leg, (hold) => hold.at > t.wait && hold.at < at)
const tailDepart = (t: Timing, at: number) =>
  (at - t.wait) / DRIVE_SPEED + held(t.leg, (hold) => hold.at > t.wait && hold.at <= at)

/**
 * What `behind` needs so it keeps `RING_GAP` to `ahead` on the tour, as three least differences:
 * between the starts, from the leader driving on at the wait point to the follower's start, and
 * between the two driving on at the wait point.
 */
interface RingNeed {
  starts: number
  leaderOn: number
  bothOn: number
}

function ringGap(ahead: Timing, behind: Timing): RingNeed {
  const low = Math.max(behind.leg.from, ahead.leg.from - RING_GAP)
  const high = Math.min(behind.leg.to, ahead.leg.to - RING_GAP)
  const points = [
    low,
    high,
    ahead.wait - RING_GAP,
    behind.wait,
    ...ahead.leg.holds.map(({ at }) => at - RING_GAP),
    ...behind.leg.holds.map(({ at }) => at),
  ].filter((at) => at >= low && at <= high)
  const need: RingNeed = { starts: -Infinity, leaderOn: -Infinity, bothOn: -Infinity }
  for (const at of points) {
    const lead = at + RING_GAP
    if (lead < ahead.wait) {
      if (lead >= ahead.leg.from) {
        need.starts = Math.max(need.starts, depart(ahead.leg, lead) - arrive(behind.leg, at))
      }
    } else if (at <= behind.wait) {
      need.leaderOn = Math.max(need.leaderOn, tailDepart(ahead, lead) - arrive(behind.leg, at))
    } else {
      need.bothOn = Math.max(need.bothOn, tailDepart(ahead, lead) - tailArrive(behind, at))
    }
  }
  return need
}

type Edge = readonly [from: number, to: number, weight: number]

/**
 * Earliest times for every start (node j) and every driving on at the wait point (node n + j)
 * under least differences, or null if they contradict each other.
 */
function earliest(count: number, edges: readonly Edge[]): number[] | null {
  const times = new Array<number>(2 * count).fill(0)
  for (let round = 0; round <= 2 * count; round++) {
    let changed = false
    for (const [from, to, weight] of edges) {
      if (times[from] + weight > times[to] + 1e-9) {
        times[to] = times[from] + weight
        changed = true
      }
    }
    if (!changed) return times
  }
  return null
}

// How long before `back` is home `out` may begin to leave: a bay and a hall vehicle are apart while
// the bay one is down the depot, the other never goes there.
function overlap(back: Turn, out: Turn): number {
  if (back.berth === 'bay' && out.berth === 'hall')
    return Math.min(back.enterApart ?? 0, back.enter)
  if (back.berth === 'hall' && out.berth === 'bay') return Math.min(out.leaveApart ?? 0, out.leave)
  return 0
}

// In the depot, vehicle j leaves right after vehicle j - lag is back, or already while they are
// apart, and the next one comes back only once j is through the junction: at most `lag` out, never one leaving while one comes back.
function edgesFor(
  timings: readonly Timing[],
  needs: readonly RingNeed[],
  lag: number,
  cycle: number,
): Edge[] {
  const count = timings.length
  const edges: Edge[] = []
  const wrap = (index: number) => ({
    node: ((index % count) + count) % count,
    shift: Math.floor(index / count) * cycle,
  })
  timings.forEach((t, j) => {
    const { turn } = t
    edges.push([j, count + j, t.toWait])
    edges.push([count + j, j, t.home + turn.leave - cycle])

    const back = wrap(j - lag)
    const returning = timings[back.node]
    edges.push([
      count + back.node,
      j,
      returning.home - overlap(returning.turn, turn) + turn.leave + back.shift,
    ])
    const next = wrap(j - lag + 1)
    edges.push([j, count + next.node, t.outward - next.shift])

    const before = wrap(j - 1)
    const need = needs[j]
    edges.push([before.node, j, Math.max(turn.leave, need.starts) + before.shift])
    if (need.leaderOn > -Infinity)
      edges.push([count + before.node, j, need.leaderOn + before.shift])
    if (need.bothOn > -Infinity) {
      edges.push([count + before.node, count + j, need.bothOn + before.shift])
    }
  })
  return edges
}

/** Everything of the turns a schedule depends on; equal keys give equal schedules. */
export const scheduleKey = (turns: readonly Turn[]) =>
  turns
    .map(
      ({ module, stops, from, to, leave, enter, berth, enterApart, leaveApart }) =>
        `${module}:${stops.join()}:${from}:${to}:${leave}:${enter}:${berth}:${enterApart}:${leaveApart}`,
    )
    .join('|')

const keyOf = (turns: readonly Turn[], length: number) => `${length}|${scheduleKey(turns)}`

function sequential(turns: readonly Turn[], length: number): Schedule {
  const legs = turns.map((turn) => legOf(turn, length, 0))
  const tours = legs.map(tourSecondsOf)
  const starts: number[] = []
  const first = turns.length > 0 ? turns[turns.length - 1].enter : 0
  let time = first
  turns.forEach((turn, index) => {
    starts.push(time + turn.leave)
    time += turn.leave + tours[index] + turn.enter
  })
  return finish(
    turns,
    length,
    starts,
    turns.map(() => 0),
    time - first,
  )
}

function finish(
  turns: readonly Turn[],
  length: number,
  starts: readonly number[],
  waits: readonly number[],
  cycle: number,
): Schedule {
  const legs = turns.map((turn, index) => legOf(turn, length, waits[index]))
  return {
    key: keyOf(turns, length),
    turns,
    pathLength: length,
    starts,
    waits,
    tours: legs.map(tourSecondsOf),
    legs,
    cycle: Number.isFinite(cycle) && cycle >= MIN_CYCLE ? cycle : MIN_CYCLE,
  }
}

/**
 * When each vehicle goes. With one or two turns they take turns as they always did: one out at a
 * time, the next leaving once the last is back. From three on up to `MAX_OUT` are out at once, in
 * the order of the turns, all the same way round, with `RING_GAP` between any two on the tour. The
 * depot road is one lane, so no two come back at once and none leaves while another comes back,
 * unless one of them is a bay vehicle down the depot where a hall vehicle never goes; one back from
 * the tour while the depot is busy waits short of the junction.
 */
function schedule(turns: readonly Turn[], length: number): Schedule {
  const plain = sequential(turns, length)
  if (turns.length < 3) return plain

  const timings = turns.map((turn) => timingOf(turn, length))
  // What each turn needs behind the one before it on the ring; the same for every cycle tried.
  const needs = timings.map((t, j) => ringGap(timings[(j - 1 + turns.length) % turns.length], t))
  const lowest = Math.max(...timings.map((t) => t.turn.leave + t.toWait + t.home))
  const timesFor = (lag: number, cycle: number) =>
    earliest(turns.length, edgesFor(timings, needs, lag, cycle))
  const solved = (cycle: number, times: number[]): Schedule => {
    const starts = times.slice(0, turns.length)
    const base = turns[turns.length - 1].enter + turns[0].leave - starts[0]
    return finish(
      turns,
      length,
      starts.map((start) => start + base),
      timings.map((t, j) => Math.max(0, times[turns.length + j] - times[j] - t.toWait)),
      cycle,
    )
  }
  // Coarse first, then back to the earliest fit in the last coarse step.
  const firstFit = (lag: number): Schedule | null => {
    for (let cycle = lowest; cycle < plain.cycle; cycle += COARSE_STEP) {
      if (!timesFor(lag, cycle)) continue
      for (let fine = Math.max(lowest, cycle - COARSE_STEP); fine <= cycle; fine += CYCLE_STEP) {
        const times = timesFor(lag, fine)
        if (times) return solved(fine, times)
      }
    }
    return null
  }
  // Waiting at the junction keeps the cycle short but looks like a jam, so it counts against it.
  const score = (plan: Schedule) =>
    plan.cycle + plan.waits.reduce((sum, wait) => sum + wait, 0) / turns.length
  let best = plain
  for (let lag = 1; lag <= Math.min(MAX_OUT, turns.length); lag++) {
    const fit = firstFit(lag)
    if (fit && score(fit) < score(best)) best = fit
  }
  return best
}

let cached: Schedule | null = null

/** The schedule for these turns; the last one is kept and handed out again while the turns are equal. */
export function tourSchedule(turns: readonly Turn[], pathLength: number): Schedule {
  if (cached?.key !== keyOf(turns, pathLength)) cached = schedule(turns, pathLength)
  return cached
}

const mod = (value: number, by: number) => ((value % by) + by) % by

/** Writes where turn `index` of the schedule stands at `time` into `into`; allocates nothing. */
export function writeFrame(
  plan: Schedule,
  index: number,
  time: number,
  into: VehicleFrame,
): VehicleFrame {
  into.along = null
  into.site = null
  into.work = 0
  into.sinceStart = Infinity
  into.sinceReturn = Infinity
  const turn = plan.turns[index] as Turn | undefined
  if (!turn || !Number.isFinite(time)) return into

  const since = time - (plan.starts[index] - turn.leave)
  if (since < 0) return into
  const tour = plan.tours[index]
  const elapsed = mod(since, plan.cycle) - turn.leave
  into.sinceStart = elapsed + turn.leave
  into.sinceReturn = elapsed >= tour ? elapsed - tour : elapsed - tour + plan.cycle
  if (elapsed < 0 || elapsed >= tour) return into
  if (turn.stops.length === 0) into.work = elapsed / tour

  const length = plan.pathLength
  const leg = plan.legs[index]
  const fraction = (distance: number) => (length > 0 ? distance / length : turn.from)
  let left = elapsed
  let at = leg.from
  for (const hold of leg.holds) {
    const drive = (hold.at - at) / DRIVE_SPEED
    if (left < drive) {
      into.along = fraction(at + left * DRIVE_SPEED)
      return into
    }
    left -= drive
    at = hold.at
    if (left <= hold.seconds) {
      into.along = fraction(hold.at)
      into.site = hold.site
      if (hold.site !== null) into.work = left / hold.seconds
      return into
    }
    left -= hold.seconds
  }
  into.along = fraction(Math.min(leg.to, at + left * DRIVE_SPEED))
  return into
}

export const restingFrame = (): VehicleFrame => ({
  along: null,
  site: null,
  work: 0,
  sinceStart: Infinity,
  sinceReturn: Infinity,
})

/** Every turn's frame at `time`, by module. */
export function tourFrames(
  turns: readonly Turn[],
  pathLength: number,
  time: number,
): Record<string, VehicleFrame> {
  const plan = tourSchedule(turns, pathLength)
  return Object.fromEntries(
    turns.map(({ module }, index) => [module, writeFrame(plan, index, time, restingFrame())]),
  )
}

/** Seconds from the start of the tour until turn `index` leaves each of its stops in the first round. */
export function firstDepartures(plan: Schedule, index: number): number[] {
  const turn = plan.turns[index] as Turn | undefined
  if (!turn) return []
  const leg = plan.legs[index]
  return leg.holds.flatMap(({ at, site }) =>
    site === null ? [] : [plan.starts[index] + depart(leg, at)],
  )
}

/**
 * Per site, 0 right after its last visit, rising to 1 a cycle later. A site whose vehicle
 * drives but has not been there yet counts as left one cycle before its first departure, as
 * if the tour had always run; a site no vehicle comes to stays due.
 */
export function siteDue(
  served: readonly (number | null | undefined)[],
  departures: readonly number[],
  count: number,
  time: number,
  cycle: number,
): number[] {
  return Array.from({ length: count }, (_, index) => {
    const first = departures[index]
    const last = served[index] ?? (first === undefined ? undefined : first - cycle)
    if (last === undefined || cycle <= 0) return 1
    return Math.min(1, Math.max(0, (time - last) / cycle))
  })
}
