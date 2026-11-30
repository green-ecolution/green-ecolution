import { beforeAll, beforeEach, describe, expect, it, vi } from 'vitest'
import { renderHook } from '@testing-library/react'
import { getI18n } from 'react-i18next'
import { HelpCircle, Ruler, Thermometer } from 'lucide-react'
import { moduleManifests } from '@/modules/registry'
import type { I18nKey, ModuleManifest, SensorAbility } from '@/modules/types'
import { CORE_ABILITIES, getUnitSymbol, sensorAbilityOf, useAbilityMeta } from './abilityMapping'

const { activeManifests } = vi.hoisted(() => ({
  activeManifests: { current: [] as ModuleManifest[] },
}))

vi.mock('@/modules/useActiveModules', () => ({
  useActiveModules: () => ({ manifests: activeManifests.current, isActive: () => true }),
}))

const level: SensorAbility = {
  ability: 'probe_level',
  labelKey: 'probe:ability.level' as I18nKey,
  icon: Ruler,
}

const probe = { key: 'probe', order: 0, abilities: [level] } as unknown as ModuleManifest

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

describe('abilities of the registered modules', () => {
  it('no two declarations name the same ability', () => {
    const abilities = [...CORE_ABILITIES, ...moduleManifests.flatMap((m) => m.abilities ?? [])].map(
      ({ ability }) => ability,
    )
    expect(new Set(abilities).size).toBe(abilities.length)
  })
})

describe('useAbilityMeta', () => {
  beforeAll(() => {
    getI18n().addResourceBundle('de', 'probe', { ability: { level: 'Füllhöhe' } })
  })

  beforeEach(() => {
    activeManifests.current = []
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

  it('labels an ability of an active module from its own catalog', () => {
    activeManifests.current = [probe]
    const { result } = renderHook(() => useAbilityMeta())
    expect(result.current('probe_level')).toMatchObject({ label: 'Füllhöhe', icon: Ruler })
  })

  it('shows an unknown ability by its raw name', () => {
    const { result } = renderHook(() => useAbilityMeta())
    expect(result.current('probe_level')).toEqual({
      label: 'probe_level',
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
