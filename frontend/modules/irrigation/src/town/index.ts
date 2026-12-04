import type { TownModuleParts } from '@green-ecolution/module-kit/components/town/types'
import { Tanker } from './Tanker'
import { Trees } from './Trees'
import { Watering } from './Watering'

const irrigationTown: TownModuleParts = { Objects: Trees, Truck: Tanker, Work: Watering }

export default irrigationTown
