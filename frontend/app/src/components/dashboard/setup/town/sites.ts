import { fractionNear, type GroundPoint } from '@green-ecolution/module-kit/components/town/path'
import type {
  TownLine,
  TownModuleParts,
  TownPlaceKind,
  TownPlot,
  TownSite,
} from '@green-ecolution/module-kit/components/town/types'
import type { Shot } from './camera'
import type { Turn } from './choreography'
import { baysOf, berthPaths } from './parking'
import { PLOTS, POSTS, shots, SITES, tourPath } from './townPlan'

/** What a module is given in the town: ground of the kind it asked for, the rest empty. */
export interface TownGround {
  sites: readonly TownSite[]
  plot: TownPlot | null
  line: TownLine | null
}

/** When the vehicle last stood at each site, kept for as long as the sites stay where they are. */
export interface ServedLog {
  sites: readonly TownSite[]
  served: (number | null)[]
}

function sameSites(a: readonly TownSite[], b: readonly TownSite[]): boolean {
  if (a.length !== b.length) return false
  for (let index = 0; index < a.length; index++) {
    const [ax, az] = a[index].at
    const [bx, bz] = b[index].at
    if (ax !== bx || az !== bz) return false
  }
  return true
}

/**
 * The log's served times for `sites`, emptied only when the sites differ in place or number:
 * dealing the ground builds new arrays for the same sites, which must not make every site due.
 */
export function servedAt(log: ServedLog, sites: readonly TownSite[]): (number | null)[] {
  if (log.sites !== sites) {
    if (!sameSites(log.sites, sites)) log.served = []
    log.sites = sites
  }
  return log.served
}

/** A module dealt nothing has no place in the town: more modules of its kind came first. */
export const hasGround = ({ sites, plot, line }: TownGround) =>
  sites.length > 0 || plot !== null || line !== null

export const SITES_PER_MODULE = 4

/** A kerb module alone of its kind keeps the sites a single module always had. */
export const LONE_MODULE_SITES = 8

/**
 * A lone kerb module gets `LONE_MODULE_SITES`; several get up to `SITES_PER_MODULE` each, fewer
 * the more they are but one while sites last. The used sites spread evenly over the town and go
 * round robin in tour order, so a module's sites stay in tour order. Plot modules get a plot
 * each while plots last; line modules share the posts round robin and all drive the tour.
 */
export function dealGround(
  modules: readonly { key: string; place: TownPlaceKind }[],
): Record<string, TownGround> {
  const ofKind = (place: TownPlaceKind) =>
    modules.filter((module) => module.place === place).map(({ key }) => key)
  const kerbs = ofKind('kerb')
  const plots = ofKind('plot')
  const lines = ofKind('line')

  const sites = new Map<string, TownSite[]>(kerbs.map((key) => [key, []]))
  if (kerbs.length > 0) {
    const perModule =
      kerbs.length === 1
        ? LONE_MODULE_SITES
        : Math.max(1, Math.min(SITES_PER_MODULE, Math.floor(SITES.length / kerbs.length)))
    const used = Math.min(SITES.length, kerbs.length * perModule)
    for (let j = 0; j < used; j++) {
      sites.get(kerbs[j % kerbs.length])?.push(SITES[Math.floor((j * SITES.length) / used)])
    }
  }

  const ground = (key: string, place: TownPlaceKind): TownGround => {
    switch (place) {
      case 'kerb':
        return { sites: sites.get(key) ?? [], plot: null, line: null }
      case 'plot':
        return { sites: [], plot: PLOTS[plots.indexOf(key)] ?? null, line: null }
      case 'line': {
        const index = lines.indexOf(key)
        const posts = POSTS.filter((_, post) => post % lines.length === index)
        return { sites: [], plot: null, line: { path: tourPath, posts } }
      }
    }
  }
  return Object.fromEntries(modules.map(({ key, place }) => [key, ground(key, place)]))
}

/** Where along `tourPath` the vehicle stands for the site: the place its stop was taken from. */
export function siteFraction(site: TownSite): number {
  return fractionNear(tourPath, site.at)
}

export interface TourModule {
  key: string
  sites: readonly TownSite[]
  plot: TownPlot | null
  line: TownLine | null
  /** The module's own step is done: its objects stand and its vehicle may drive. */
  done: boolean
  parts: Pick<TownModuleParts, 'Truck'>
}

/** How many stops the module's vehicle makes: one per site, one at its plot, none on a line. */
export const stopCount = ({ sites, plot }: Pick<TownGround, 'sites' | 'plot'>) =>
  plot ? 1 : sites.length

/**
 * The turns on the tour once a vehicle exists: a kerb module's vehicle holds at its sites, a
 * plot module's at its plot, a line module's drives round without holding; a module dealt no
 * ground has none. The stops keep the order of `sites`, which `dealGround` gives in tour order,
 * so a frame's site indexes them.
 */
export function turnsOf(modules: readonly TourModule[], vehicle: boolean): Turn[] {
  if (!vehicle) return []
  const berths = baysOf(modules)
  return modules
    .filter((module) => module.done && module.parts.Truck !== undefined && hasGround(module))
    .map(({ key, sites, plot }) => {
      const berth = berths[key] ?? 'hall'
      const { leave, enter, from, to, enterApart, leaveApart } = berthPaths(berth)
      return {
        module: key,
        stops: plot ? [fractionNear(tourPath, plot.stop.at)] : sites.map(siteFraction),
        from,
        to,
        leave: leave.seconds,
        enter: enter.seconds,
        berth: berth === 'hall' ? ('hall' as const) : ('bay' as const),
        enterApart,
        leaveApart,
      }
    })
}

const SHOT_HEIGHT = 1.5

/** A shot of the middle of the points; the whole town without any. */
export function groundShot(points: readonly GroundPoint[], zoom: number): Shot {
  if (points.length === 0) return shots.town
  const mean = (axis: 0 | 1) => points.reduce((sum, at) => sum + at[axis], 0) / points.length
  return { at: [mean(0), SHOT_HEIGHT, mean(1)], zoom }
}

export function shotFor(sites: readonly TownSite[], zoom: number): Shot {
  return groundShot(
    sites.map(({ at }) => at),
    zoom,
  )
}
