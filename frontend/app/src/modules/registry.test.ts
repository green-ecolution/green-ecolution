import { describe, expect, it } from 'vitest'
import { CORE_ABILITIES } from '@/components/sensor/detail/abilityMapping'
import { MODULE_BUILDS } from '../../modules.config'
import { moduleManifests, sortManifests } from '@green-ecolution/module-kit/modules/registry'
import {
  probeInventoryModule,
  probeTaskModule,
} from '@green-ecolution/module-kit/testing/probeManifest'
import type { ModuleManifest } from '@green-ecolution/module-kit/modules/types'
import { contributionsFor } from '@green-ecolution/module-kit/modules/objectContributions'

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

function contributionKindViolations(manifests: readonly ModuleManifest[]): string[] {
  return manifests.flatMap((manifest) => {
    if (manifest.kind.type !== 'task' || !manifest.kind.buildsOn) return []
    const { buildsOn } = manifest.kind
    const declared = manifests.find((other) => other.key === buildsOn)?.objects ?? []
    return (manifest.objectContributions ?? [])
      .filter(({ kind }) => !declared.some((object) => object.kind === kind))
      .map(
        ({ kind }) => `${manifest.key} contributes to ${buildsOn}.${kind}, which is not declared`,
      )
  })
}

function mapFilterViolations(manifests: readonly ModuleManifest[]): string[] {
  return manifests.flatMap((manifest) =>
    (manifest.objectContributions ?? []).flatMap(({ kind, filters, mapFilters }) =>
      (mapFilters ?? [])
        .filter((name) => !(filters ?? []).some((filter) => filter.name === name))
        .map(
          (name) => `${manifest.key} maps the filter ${name} on ${kind}, which it does not declare`,
        ),
    ),
  )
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

describe('registered contributions', () => {
  it('only target object kinds their inventory declares', () => {
    expect(contributionKindViolations(moduleManifests)).toEqual([])
  })

  it('only map filters they declare', () => {
    expect(mapFilterViolations(moduleManifests)).toEqual([])
  })
})

describe('mapFilterViolations', () => {
  it('accepts map filters the contribution declares', () => {
    expect(mapFilterViolations([probeInventoryModule(), probeTaskModule()])).toEqual([])
  })

  it('flags a map filter the contribution does not declare', () => {
    const task = probeTaskModule()
    const misdeclared = {
      ...task,
      objectContributions: [{ ...task.objectContributions![0], mapFilters: ['status', 'missing'] }],
    }
    expect(mapFilterViolations([misdeclared])).toEqual([
      'chore maps the filter missing on item, which it does not declare',
    ])
  })
})

describe('contributionKindViolations', () => {
  it('accepts a contribution to a declared kind', () => {
    expect(contributionKindViolations([probeInventoryModule(), probeTaskModule()])).toEqual([])
  })

  it('flags a contribution to a kind the inventory does not declare', () => {
    const task = probeTaskModule()
    const misdeclared = {
      ...task,
      objectContributions: [{ ...task.objectContributions![0], kind: 'unlisted' }],
    }
    expect(contributionKindViolations([probeInventoryModule(), misdeclared])).toHaveLength(1)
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

describe('contributionsFor', () => {
  const item = { module: 'stock', kind: 'item' }
  const active = new Set(['stock', 'chore'])
  const contributing = (
    key: string,
    order: number,
    buildsOn: string,
    kind: string,
  ): ModuleManifest => ({
    ...probeTaskModule(),
    key,
    order,
    kind: { type: 'task', buildsOn },
    objectContributions: [{ kind, statesByIds: () => ({ queryKey: [key] }) }],
  })

  it('returns the active task contribution for the object kind', () => {
    const found = contributionsFor([probeInventoryModule(), probeTaskModule()], active, item)
    expect(found.map(({ manifest }) => manifest.key)).toEqual(['chore'])
    expect(found[0].contribution.kind).toBe('item')
  })

  it('returns nothing for an inactive task', () => {
    expect(
      contributionsFor([probeInventoryModule(), probeTaskModule()], new Set(['stock']), item),
    ).toEqual([])
  })

  it('ignores a task that builds on another inventory', () => {
    const manifests = [contributing('a', 0, 'other', 'item'), contributing('b', 0, 'stock', 'item')]
    const found = contributionsFor(manifests, new Set(['a', 'b']), item)
    expect(found.map(({ manifest }) => manifest.key)).toEqual(['b'])
  })

  it('ignores a contribution that names another object kind', () => {
    const manifests = [contributing('a', 0, 'stock', 'box'), contributing('b', 0, 'stock', 'item')]
    const found = contributionsFor(manifests, new Set(['a', 'b']), item)
    expect(found.map(({ manifest }) => manifest.key)).toEqual(['b'])
  })

  it('sorts several tasks by order', () => {
    const manifests = [
      contributing('late', 5, 'stock', 'item'),
      contributing('early', 1, 'stock', 'item'),
    ]
    const found = contributionsFor(manifests, new Set(['late', 'early']), item)
    expect(found.map(({ manifest }) => manifest.key)).toEqual(['early', 'late'])
  })
})

describe('probe item contribution', () => {
  it('reads the states by ids and by bbox through the chore endpoints', async () => {
    const { probeItemContribution } =
      await import('@green-ecolution/module-kit/testing/probeManifest')
    const byIds = probeItemContribution.statesByIds(['i1', 'i2'])
    const states = await (byIds.queryFn as () => Promise<unknown>)()
    expect(states).toEqual({ i1: { status: 'ok' }, i2: { status: 'ok' } })
    const inBox = probeItemContribution.statesInBbox?.('1,2,3,4')
    expect(await (inBox?.queryFn as () => Promise<unknown>)()).toEqual({
      'item-1': { status: 'late' },
    })
  })
})
