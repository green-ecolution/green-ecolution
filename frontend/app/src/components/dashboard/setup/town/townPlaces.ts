import {
  pointAlong,
  type GroundPoint,
  type PathPoint,
} from '@green-ecolution/module-kit/components/town/path'
import type { I18nKey, ModuleManifest, ModuleTown } from '@green-ecolution/module-kit/modules/types'
import type { SetupStep, SetupStepKey } from '../setupSteps'
import { HOVER_ZOOM, type Shot } from './camera'
import { dealGround, groundShot, type TownGround } from './sites'
import {
  blocks,
  depotAt,
  depotBuilding,
  gatewayAt,
  hallAt,
  parkingBays,
  shots,
  tourPath,
} from './townPlan'

export interface TownPlace {
  placeKey: I18nKey
  textKey: I18nKey
  /** World point the marker stands on. */
  anchor: readonly [number, number, number]
  shot: Shot
}

type CorePlaceKey = 'modules' | 'station' | 'vehicle' | 'sensor'

const MARKER_LIFT = 1.2
const OBJECT_TOP = 4.5

const hall = blocks.find(({ x, z }) => x === hallAt[0] && z === hallAt[1])
const hallTop = (hall?.height ?? 0) + (hall?.roofHeight ?? 0)
const [gateX, gateZ] = tourPath[0]

// Between the gate and the first bay in use, which moves when vehicles start living in the hall.
function vehiclePlace({ at: [bayX, bayZ] }: PathPoint): TownPlace {
  return {
    placeKey: 'dashboard:setup.town.vehicle.place',
    textKey: 'dashboard:setup.town.vehicle.text',
    anchor: [(gateX + bayX) / 2, 4 + MARKER_LIFT, (gateZ + bayZ) / 2],
    shot: shots.vehicles,
  }
}

const corePlaces: Record<CorePlaceKey, TownPlace> = {
  modules: {
    placeKey: 'dashboard:setup.town.modules.place',
    textKey: 'dashboard:setup.town.modules.text',
    anchor: [hallAt[0], hallTop + MARKER_LIFT, hallAt[1]],
    shot: shots.hall,
  },
  station: {
    placeKey: 'dashboard:setup.town.station.place',
    textKey: 'dashboard:setup.town.station.text',
    anchor: [depotAt[0], depotBuilding.height + depotBuilding.roofHeight + MARKER_LIFT, depotAt[1]],
    shot: shots.depot,
  },
  vehicle: vehiclePlace(parkingBays[0]),
  sensor: {
    placeKey: 'dashboard:setup.town.sensor.place',
    textKey: 'dashboard:setup.town.sensor.text',
    anchor: [gatewayAt[0], gatewayAt[1] + 4 + MARKER_LIFT, gatewayAt[2]],
    shot: shots.gateway,
  },
}

// While the station is open only corner marks lie on its plot; the marker stands on the plot.
const openStation: TownPlace = {
  ...corePlaces.station,
  anchor: [depotAt[0], MARKER_LIFT, depotAt[1]],
}

const townOf = (manifests: readonly ModuleManifest[], module: string): ModuleTown | undefined =>
  manifests.find(({ key }) => key === module)?.dashboard?.setupStep?.town

/** The modules whose step is listed and that bring a place in the town, in step order. */
export function townModules(
  steps: readonly SetupStep[],
  manifests: readonly ModuleManifest[],
): { key: string; town: ModuleTown }[] {
  return steps.flatMap(({ module }) => {
    const town = module === undefined ? undefined : townOf(manifests, module)
    return module !== undefined && town ? [{ key: module, town }] : []
  })
}

/** The ground per module key, dealt over the modules with a place in the town. */
export function townGrounds(
  steps: readonly SetupStep[],
  manifests: readonly ModuleManifest[],
): Record<string, TownGround> {
  return dealGround(
    townModules(steps, manifests).map(({ key, town }) => ({ key, place: town.place ?? 'kerb' })),
  )
}

/**
 * The points the module's marker and shot are about: its sites, its plot, or the middle of its
 * line, where the posts' mean would lie inside the ring, off every post.
 */
function groundPoints({ sites, plot, line }: TownGround): readonly GroundPoint[] {
  if (sites.length > 0) return sites.map(({ at }) => at)
  if (plot) return [plot.at]
  if (!line) return []
  const middlePost = line.posts[Math.floor((line.posts.length - 1) / 2)]
  if (middlePost) return [middlePost]
  return line.path.length > 1 ? [pointAlong(line.path, 0.5).at] : []
}

/** The marker stands on the point nearest the middle of the module's points, where its shot looks. */
function moduleSpot(points: readonly GroundPoint[]): Pick<TownPlace, 'anchor' | 'shot'> {
  const shot = groundShot(points, HOVER_ZOOM)
  const distance = ([x, z]: GroundPoint) => Math.hypot(x - shot.at[0], z - shot.at[2])
  const [x, z] = points.reduce((best, point) => (distance(point) < distance(best) ? point : best))
  return { anchor: [x, OBJECT_TOP + MARKER_LIFT, z], shot }
}

/** The place of every step that has one; a module without a place in the town has none. */
export function townPlaces(
  steps: readonly SetupStep[],
  manifests: readonly ModuleManifest[],
  firstBay: PathPoint = parkingBays[0],
): Partial<Record<SetupStepKey, TownPlace>> {
  const grounds = townGrounds(steps, manifests)
  const places: Partial<Record<SetupStepKey, TownPlace>> = {}
  for (const step of steps) {
    if (step.module === undefined) {
      places[step.key] =
        step.key === 'station' && !step.done
          ? openStation
          : step.key === 'vehicle'
            ? vehiclePlace(firstBay)
            : corePlaces[step.key as CorePlaceKey]
      continue
    }
    const town = townOf(manifests, step.module)
    const ground = grounds[step.module]
    const points = ground ? groundPoints(ground) : []
    if (!town || points.length === 0) continue
    places[step.key] = {
      placeKey: town.placeKey,
      textKey: town.placeTextKey,
      ...moduleSpot(points),
    }
  }
  return places
}
