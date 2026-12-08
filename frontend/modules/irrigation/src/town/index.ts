import type { TownModuleParts } from '@green-ecolution/module-kit/components/town/types'
import { Tanker } from './Tanker'
import { Watering } from './Watering'

const irrigationTown: Pick<TownModuleParts, 'Truck' | 'Work'> = {
  Truck: Tanker,
  Work: Watering,
}

export default irrigationTown
