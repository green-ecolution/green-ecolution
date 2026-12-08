import type { TownModuleParts } from '@green-ecolution/module-kit/components/town/types'
import { Emptying } from './Emptying'
import { RefuseTruck } from './RefuseTruck'

const wasteTown: Pick<TownModuleParts, 'Truck' | 'Work'> = {
  Truck: RefuseTruck,
  Work: Emptying,
}

export default wasteTown
