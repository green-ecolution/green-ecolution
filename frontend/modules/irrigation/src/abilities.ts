import { Droplets, Gauge } from 'lucide-react'
import type { SensorAbility } from '@green-ecolution/module-kit/modules/types'
import { depthColor } from './lib/soilMoistureChart'

export const irrigationAbilities: readonly SensorAbility[] = [
  {
    ability: 'soil_moisture',
    labelKey: 'irrigation:sensor.ability.soil_moisture',
    icon: Droplets,
    depthColor,
  },
  { ability: 'soil_tension', labelKey: 'irrigation:sensor.ability.soil_tension', icon: Gauge },
]
