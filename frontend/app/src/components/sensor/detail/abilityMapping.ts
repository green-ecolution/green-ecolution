import type { ComponentType } from 'react'
import { useTranslation } from 'react-i18next'
import { BatteryMedium, CloudDrizzle, HelpCircle, Thermometer } from 'lucide-react'
import { moduleManifests } from '@green-ecolution/module-kit/modules/registry'
import type { ModuleManifest, SensorAbility } from '@green-ecolution/module-kit/modules/types'

export interface AbilityMeta {
  label: string
  icon: ComponentType<{ className?: string }>
  deviceHealth: boolean
  depthColor?: (depthCm: number, index: number) => string
}

export const CORE_ABILITIES: readonly SensorAbility[] = [
  {
    ability: 'battery',
    labelKey: 'sensor:ability.battery',
    icon: BatteryMedium,
    deviceHealth: true,
  },
  { ability: 'temperature', labelKey: 'sensor:ability.temperature', icon: Thermometer },
  { ability: 'humidity', labelKey: 'sensor:ability.humidity', icon: CloudDrizzle },
]

const UNIT_SYMBOL: Record<string, string> = {
  percent: '%',
  centibar: 'cbar',
  celsius: '°C',
  ohm: 'Ω',
  volt: 'V',
  centimeter: 'cm',
}

/** A stored ability keeps its module's wording even where the module is switched off. */
export function sensorAbilityOf(
  ability: string,
  manifests: readonly ModuleManifest[] = moduleManifests,
): SensorAbility | undefined {
  return [...CORE_ABILITIES, ...manifests.flatMap((m) => m.abilities ?? [])].find(
    (declared) => declared.ability === ability,
  )
}

/** Core abilities and those of every registered module; any other shows its raw name. */
export const useAbilityMeta = (): ((ability: string) => AbilityMeta) => {
  const { i18n } = useTranslation()
  return (ability: string): AbilityMeta => {
    const declared = sensorAbilityOf(ability)
    if (!declared) return { label: ability, icon: HelpCircle, deviceHealth: false }
    return {
      label: i18n.t(declared.labelKey),
      icon: declared.icon,
      deviceHealth: declared.deviceHealth ?? false,
      depthColor: declared.depthColor,
    }
  }
}

export const getUnitSymbol = (unit: string): string => UNIT_SYMBOL[unit] ?? unit
