import type { ComponentType, RefObject } from 'react'
import type { Group } from 'three'
import type { GroundPoint, PathPoint } from './path'

export interface TownSite {
  at: GroundPoint
  /** Where the vehicle stands while it serves the site. */
  stop: PathPoint
}

/** Written by the core's choreography every frame; a module reads it in `useFrame`. */
export interface TownModuleState {
  /** 0 to 1: how far the module's objects have come up. */
  grown: number
  /** 0 to 1: how far the module's sensor has come in. */
  sensor: number
  /** Index into `sites` the vehicle works at; it matches because the core deals sites in tour order. */
  site: number | null
  /** 0 to 1 over the stop. */
  work: number
  /** Per site, 0 right after it was served, rising to 1 until the next visit. */
  due: number[]
  /** Seconds; stands still under reduced motion. */
  time: number
}

export interface TownPartProps {
  sites: readonly TownSite[]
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
  /** The body on `VehicleBase`; the core places and turns it. */
  Truck: ComponentType<TownTruckProps>
  /** Drawn in world space. */
  Work: ComponentType<TownPartProps>
}
