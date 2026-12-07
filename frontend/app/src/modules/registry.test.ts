import { describe, expect, it } from 'vitest'
import { CORE_ABILITIES } from '@/components/sensor/detail/abilityMapping'
import { MODULE_BUILDS } from '../../modules.config'
import { moduleManifests, sortManifests } from '@green-ecolution/module-kit/modules/registry'
import {
  probeInventoryModule,
  probeTaskModule,
} from '@green-ecolution/module-kit/testing/probeManifest'
import type { ModuleManifest } from '@green-ecolution/module-kit/modules/types'

const fake = (key: string, order: number) => ({ key, order }) as ModuleManifest

const kinded = (key: string, kind: ModuleManifest['kind']) => ({ key, kind }) as ModuleManifest

function kindViolations(manifests: readonly ModuleManifest[]): string[] {
  return manifests.flatMap((manifest) => {
    if (manifest.kind.type !== 'task' || !manifest.kind.buildsOn) return []
    const { buildsOn } = manifest.kind
    const inventory = manifests.find((other) => other.key === buildsOn)
    return inventory?.kind.type === 'inventory'
      ? []
      : [`${manifest.key} builds on ${buildsOn}, which is not a selected inventory`]
  })
}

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

  it('has every task build on a selected inventory', () => {
    expect(kindViolations(moduleManifests)).toEqual([])
  })
})

describe('kindViolations', () => {
  it('accepts a task on a selected inventory and a task without one', () => {
    expect(
      kindViolations([
        kinded('stock', { type: 'inventory' }),
        kinded('work', { type: 'task', buildsOn: 'stock' }),
        kinded('free', { type: 'task' }),
      ]),
    ).toEqual([])
  })

  it('accepts the neutral inventory and task probes together and flags the task alone', () => {
    expect(kindViolations([probeInventoryModule(), probeTaskModule()])).toEqual([])
    expect(kindViolations([probeTaskModule()])).toHaveLength(1)
  })

  it('flags a task on a key that is not selected', () => {
    expect(kindViolations([kinded('work', { type: 'task', buildsOn: 'stock' })])).toHaveLength(1)
  })

  it('flags a task on another task', () => {
    expect(
      kindViolations([
        kinded('base', { type: 'task' }),
        kinded('work', { type: 'task', buildsOn: 'base' }),
      ]),
    ).toHaveLength(1)
  })
})
