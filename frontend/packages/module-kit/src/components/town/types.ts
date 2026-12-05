import type { ComponentType, RefObject } from 'react'
import type { Group } from 'three'
import type { GroundPoint, PathPoint } from './path'

/** The kind of place a module asks for in the town. */
export type TownPlaceKind = 'kerb' | 'plot' | 'line'

export interface TownSite {
  at: GroundPoint
  /** On the carriageway at the kerb, beside `at`. */
  gutter: GroundPoint
  /** Where the vehicle stands while it serves the site. */
  stop: PathPoint
}

export interface TownPlot {
  /** The middle of the plot. */
  at: GroundPoint
  /** Along x. */
  width: number
  /** Along z. */
  depth: number
  /** Where the vehicle stands: on the tour, level with the plot, which may lie back behind the kerb sites along that road. */
  stop: PathPoint
}

export interface TownLine {
  /** The road the tour follows. */
  path: readonly GroundPoint[]
  /** The module's share of fixed spots beside the road, on its side away from the camera. */
  posts: readonly GroundPoint[]
}

/** Written by the core's choreography every frame; a module reads it in `useFrame`. */
export interface TownModuleState {
  /** 0 to 1: how far the module's objects have come up. */
  grown: number
  /** 0 to 1: how far the module's sensor has come in. */
  sensor: number
  /**
   * Index into `sites` the vehicle works at, it matches because the core deals sites in tour
   * order; 0 while it works at the plot. Null otherwise, and always for a vehicle without stops.
   */
  site: number | null
  /** 0 to 1 over the stop; for a vehicle without stops, over its whole lap. */
  work: number
  /** 0 to 1 along the tour, which `line.path` follows, while the module's vehicle is on it, else null. */
  along: number | null
  /** Per site, or one entry for the plot, none on a line: 0 right after it was served, rising to 1 until the next visit. */
  due: number[]
  /** Seconds; stands still under reduced motion. */
  time: number
}

/** A module gets the ground of the kind it asked for; the other kinds stay empty. */
export interface TownPartProps {
  sites: readonly TownSite[]
  plot: TownPlot | null
  line: TownLine | null
  state: RefObject<TownModuleState>
  isStatic: boolean
}

export interface TownTruckProps extends TownPartProps {
  wheels: RefObject<Group[]>
}

/**
 * Frame code must not throw: `useFrame` runs outside every React error boundary, and a throw
 * there cuts off the rest of every frame, so the whole town freezes and no fallback steps in.
 */
export interface TownModuleParts {
  Objects: ComponentType<TownPartProps>
  /** The body on `VehicleBase`; the core places and turns it. A module without one has no vehicle. */
  Truck?: ComponentType<TownTruckProps>
  /** Drawn in world space. */
  Work?: ComponentType<TownPartProps>
}
