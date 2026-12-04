import type { TownModuleParts } from '@green-ecolution/module-kit/components/town/types'
import { Bins } from './Bins'
import { Emptying } from './Emptying'
import { RefuseTruck } from './RefuseTruck'

const wasteTown: TownModuleParts = { Objects: Bins, Truck: RefuseTruck, Work: Emptying }

export default wasteTown
