import { beforeAll, describe, expect, it, vi } from 'vitest'
import { renderHook } from '@testing-library/react'
import { getI18n } from 'react-i18next'
import { HelpCircle, Thermometer } from 'lucide-react'
import type {
  I18nKey,
  ModuleManifest,
  SensorAbility,
} from '@green-ecolution/module-kit/modules/types'
import { getUnitSymbol, sensorAbilityOf, useAbilityMeta } from './abilityMapping'

const { level, probe } = vi.hoisted(() => {
  const level: SensorAbility = {
    ability: 'probe_level',
    labelKey: 'probe:ability.level' as I18nKey,
    icon: () => null,
  }
  const probe = { key: 'probe', order: 0, abilities: [level] } as unknown as ModuleManifest
  return { level, probe }
})

vi.mock('@green-ecolution/module-kit/modules/registry', () => ({ moduleManifests: [probe] }))

// Activation must not matter: no module is active anywhere.
vi.mock('@green-ecolution/module-kit/modules/useActiveModules', () => ({
  useActiveModules: () => ({ manifests: [], isActive: () => false }),
  useActiveModulesOptional: () => ({ manifests: [], isActive: () => false }),
}))

describe('sensorAbilityOf', () => {
  it('knows the core device abilities without any module', () => {
    expect(sensorAbilityOf('battery', [])?.deviceHealth).toBe(true)
    expect(sensorAbilityOf('temperature', [])?.icon).toBe(Thermometer)
  })

  it('takes the other abilities from the given modules only', () => {
    expect(sensorAbilityOf('probe_level', [probe])).toBe(level)
    expect(sensorAbilityOf('probe_level', [])).toBeUndefined()
  })
})

describe('useAbilityMeta', () => {
  beforeAll(() => {
    getI18n().addResourceBundle('de', 'probe', { ability: { level: 'Füllhöhe' } })
  })

  it('labels a core ability from the core catalog', () => {
    const { result } = renderHook(() => useAbilityMeta())
    expect(result.current('temperature')).toMatchObject({
      label: 'Temperatur',
      icon: Thermometer,
      deviceHealth: false,
    })
    expect(result.current('battery').deviceHealth).toBe(true)
  })

  it('labels an ability of a module from its own catalog, active or not', () => {
    const { result } = renderHook(() => useAbilityMeta())
    expect(result.current('probe_level')).toMatchObject({ label: 'Füllhöhe', icon: level.icon })
  })

  it('shows an undeclared ability by its raw name', () => {
    const { result } = renderHook(() => useAbilityMeta())
    expect(result.current('probe_unknown')).toEqual({
      label: 'probe_unknown',
      icon: HelpCircle,
      deviceHealth: false,
    })
  })
})

describe('getUnitSymbol', () => {
  it('maps the known units and passes others through', () => {
    expect(getUnitSymbol('centimeter')).toBe('cm')
    expect(getUnitSymbol('volt')).toBe('V')
    expect(getUnitSymbol('lux')).toBe('lux')
  })
})
