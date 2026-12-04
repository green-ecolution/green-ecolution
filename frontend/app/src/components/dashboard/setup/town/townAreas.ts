import type { I18nKey } from '@green-ecolution/module-kit/modules/types'
import type { SetupStepKey } from '../setupSteps'

export interface TownArea {
  /** World point the marker stands on. */
  anchor: readonly [x: number, y: number, z: number]
  /** Ground rectangle of the area: centre x, centre z, width, depth. */
  rect: readonly [x: number, z: number, width: number, depth: number]
  placeKey: I18nKey
  textKey: I18nKey
}

export type TownAreaKey = 'modules' | 'objects' | 'station' | 'vehicle' | 'sensor'

export const townAreas: Record<TownAreaKey, TownArea> = {
  modules: {
    anchor: [-12, 12, -9],
    rect: [-13, -9.5, 13, 11],
    placeKey: 'dashboard:setup.town.modules.place',
    textKey: 'dashboard:setup.town.modules.text',
  },
  objects: {
    anchor: [11, 6, -8.5],
    rect: [11, -8.5, 19, 12],
    placeKey: 'dashboard:setup.town.objects.place',
    textKey: 'dashboard:setup.town.objects.text',
  },
  station: {
    anchor: [-14, 6, 7],
    rect: [-14, 7, 12, 7.5],
    placeKey: 'dashboard:setup.town.station.place',
    textKey: 'dashboard:setup.town.station.text',
  },
  vehicle: {
    anchor: [-5.3, 5, 12.5],
    rect: [-5.3, 12.8, 4.4, 8.4],
    placeKey: 'dashboard:setup.town.vehicle.place',
    textKey: 'dashboard:setup.town.vehicle.text',
  },
  sensor: {
    anchor: [9, 7, 4.6],
    rect: [9.5, 6, 14, 5.5],
    placeKey: 'dashboard:setup.town.sensor.place',
    textKey: 'dashboard:setup.town.sensor.text',
  },
}

export const townAreaKeys = Object.keys(townAreas) as TownAreaKey[]

/** Interim: every module's objects share the park until the town grows one area per module. */
export const townAreaKeyOf = (key: SetupStepKey): TownAreaKey =>
  key.startsWith('objects:') ? 'objects' : (key as TownAreaKey)
