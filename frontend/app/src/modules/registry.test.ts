import { describe, expect, it } from 'vitest'
import { CORE_ABILITIES } from '@/components/sensor/detail/abilityMapping'
import { MODULE_BUILDS } from '../../modules.config'
import { moduleManifests, sortManifests } from '@green-ecolution/module-kit/modules/registry'
import type { ModuleManifest } from '@green-ecolution/module-kit/modules/types'

const fake = (key: string, order: number) => ({ key, order }) as ModuleManifest

describe('module registry', () => {
  // CI runs the core suite with GE_MODULES empty; an unset variable would select every module
  it.runIf(process.env.GE_MODULES === '')('holds no module when GE_MODULES is empty', () => {
    expect(MODULE_BUILDS).toEqual([])
    expect(moduleManifests).toEqual([])
  })

  it('sorts by order', () => {
    expect(sortManifests([fake('b', 20), fake('a', 10)]).map((m) => m.key)).toEqual(['a', 'b'])
  })

  it('breaks a tie by key', () => {
    expect(sortManifests([fake('b', 10), fake('a', 10)]).map((m) => m.key)).toEqual(['a', 'b'])
  })

  it('orders keys by code point, the same for every browser locale', () => {
    expect(sortManifests([fake('a', 10), fake('B', 10)]).map((m) => m.key)).toEqual(['B', 'a'])
  })

  it('holds one manifest per module directory, keyed like the directory', () => {
    expect(moduleManifests.map((m) => m.key).sort()).toEqual(MODULE_BUILDS.map((b) => b.key).sort())
  })

  it('is sorted', () => {
    expect(moduleManifests).toEqual(sortManifests(moduleManifests))
  })
})

describe('registered modules', () => {
  it('declare no ability twice, neither among themselves nor against the core', () => {
    const abilities = [...CORE_ABILITIES, ...moduleManifests.flatMap((m) => m.abilities ?? [])].map(
      ({ ability }) => ability,
    )
    expect(new Set(abilities).size).toBe(abilities.length)
  })
})
