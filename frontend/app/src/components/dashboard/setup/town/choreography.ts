export interface Turn {
  module: string
  /** Fractions along `tourPath`, ascending. */
  stops: readonly number[]
}

export interface TourFrame {
  /** Whose vehicle is out, or about to leave the depot. */
  module: string | null
  along: number
  /** Index into the turn's stops while the vehicle holds there. */
  site: number | null
  /** 0 to 1 over the hold. */
  work: number
}

export const STOP_SECONDS = 4
export const DEPOT_SECONDS = 2
/** Ground units per second. */
export const DRIVE_SPEED = 8

const idle: TourFrame = { module: null, along: 0, site: null, work: 0 }

function frameWithin(turn: Turn, driveSeconds: number, elapsed: number): TourFrame {
  const { module, stops } = turn
  if (elapsed < DEPOT_SECONDS) return { module, along: 0, site: null, work: 0 }

  const driving = (from: number, seconds: number): TourFrame => ({
    module,
    along: driveSeconds > 0 ? Math.min(1, from + seconds / driveSeconds) : 1,
    site: null,
    work: 0,
  })

  let left = elapsed - DEPOT_SECONDS
  let from = 0
  for (const [site, stop] of stops.entries()) {
    const leg = (stop - from) * driveSeconds
    if (left < leg) return driving(from, left)
    left -= leg
    if (left <= STOP_SECONDS) return { module, along: stop, site, work: left / STOP_SECONDS }
    left -= STOP_SECONDS
    from = stop
  }
  return driving(from, left)
}

/**
 * The vehicles take turns, one after the other and over again: each waits at
 * the depot, drives the whole tour at one speed, holds at its stops and comes
 * back before the next one leaves, so no two are out at once.
 */
export function tourFrame(turns: readonly Turn[], pathLength: number, time: number): TourFrame {
  const active = turns.filter(({ stops }) => stops.length > 0)
  if (active.length === 0) return idle

  const driveSeconds = Math.max(0, pathLength) / DRIVE_SPEED
  const durations = active.map(
    ({ stops }) => DEPOT_SECONDS + driveSeconds + stops.length * STOP_SECONDS,
  )
  const cycle = durations.reduce((sum, seconds) => sum + seconds, 0)

  let left = ((time % cycle) + cycle) % cycle
  for (const [index, turn] of active.entries()) {
    if (left < durations[index]) return frameWithin(turn, driveSeconds, left)
    left -= durations[index]
  }
  // Only reached through rounding at the very end of the cycle.
  return frameWithin(active[active.length - 1], driveSeconds, durations[durations.length - 1])
}
