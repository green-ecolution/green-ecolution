import { fractionNear } from '@green-ecolution/module-kit/components/town/path'
import type { TownSite } from '@green-ecolution/module-kit/components/town/types'
import type { Shot } from './camera'
import type { Turn } from './choreography'
import { shots, tourPath } from './townPlan'

/** Round robin in module order, so the modules share the town between them. */
export function assignSites(
  modules: readonly string[],
  sites: readonly TownSite[],
): Record<string, TownSite[]> {
  const assigned: Record<string, TownSite[]> = Object.fromEntries(
    modules.map((module) => [module, []]),
  )
  if (modules.length === 0) return assigned
  sites.forEach((site, index) => assigned[modules[index % modules.length]].push(site))
  return assigned
}

/** Where along `tourPath` the vehicle stands for the site: the place its stop was taken from. */
export function siteFraction(site: TownSite): number {
  return fractionNear(tourPath, site.at)
}

export interface TourModule {
  key: string
  sites: readonly TownSite[]
  /** The module's own step is done: its objects stand and its vehicle may drive. */
  done: boolean
}

/**
 * The turns on the tour once a vehicle exists. The stops keep the order of `sites`, which
 * `SITES` and `assignSites` give in tour order, so a frame's site indexes the module's sites.
 */
export function turnsOf(modules: readonly TourModule[], vehicle: boolean): Turn[] {
  if (!vehicle) return []
  return modules
    .filter(({ done }) => done)
    .map(({ key, sites }) => ({ module: key, stops: sites.map(siteFraction) }))
}

const SHOT_HEIGHT = 1.5

export function shotFor(sites: readonly TownSite[], zoom: number): Shot {
  if (sites.length === 0) return shots.town
  const mean = (axis: 0 | 1) => sites.reduce((sum, { at }) => sum + at[axis], 0) / sites.length
  return { at: [mean(0), SHOT_HEIGHT, mean(1)], zoom }
}
