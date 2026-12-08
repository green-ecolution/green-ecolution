import { describe, expect, it } from 'vitest'
import type { ObjectContribution } from '../modules/types'
import { probeTarget, probeTargetManifest } from '../testing/targetManifest'
import {
  sensorListFiltersOf,
  sensorTargetKinds,
  soleTargetKind,
  targetDescriptor,
  targetTextKey,
} from './targets'
import {
  probeInventoryModule,
  probeItemContribution,
  probeKey,
  probeTaskModule,
} from '../testing/probeManifest'

const probe = probeTarget('probe', 'probe')
const bin = probeTarget('beta', 'bin')
const manifests = [probeTargetManifest('probe', [probe]), probeTargetManifest('beta', [bin])]

describe('targetDescriptor', () => {
  it('finds the target kind of the module the reference names', () => {
    expect(targetDescriptor(manifests, { module: 'beta', kind: 'bin', id: 'b-1' })).toBe(bin)
  })

  it('does not mix up a kind of the same name in another module', () => {
    expect(targetDescriptor(manifests, { module: 'probe', kind: 'bin', id: 'b-1' })).toBeUndefined()
  })

  it('knows nothing about a missing reference or an unregistered module', () => {
    expect(targetDescriptor(manifests, null)).toBeUndefined()
    expect(targetDescriptor(manifests, undefined)).toBeUndefined()
    expect(targetDescriptor(manifests, { module: 'roads', kind: 'sign', id: 's' })).toBeUndefined()
  })
})

describe('sensorTargetKinds', () => {
  it('lists every target kind together with its module', () => {
    expect(sensorTargetKinds(manifests)).toEqual([
      { module: 'probe', target: probe },
      { module: 'beta', target: bin },
    ])
  })
})

describe('soleTargetKind', () => {
  it('names the kind when only one is on offer', () => {
    expect(soleTargetKind([manifests[0]])).toBe(probe)
  })

  it('names none when the user has to choose', () => {
    expect(soleTargetKind(manifests)).toBeUndefined()
    expect(soleTargetKind([])).toBeUndefined()
  })
})

describe('targetTextKey', () => {
  it('takes the wording the target module gives', () => {
    const worded = probeTarget('probe', 'probe', { texts: { reassignAction: probeKey('label') } })
    expect(targetTextKey(worded, 'reassignAction', 'sensor:actions.reassign')).toBe(
      probeKey('label'),
    )
  })

  it('keeps the core text otherwise', () => {
    expect(targetTextKey(probe, 'reassignAction', 'sensor:actions.reassign')).toBe(
      'sensor:actions.reassign',
    )
    expect(targetTextKey(undefined, 'reassignAction', 'sensor:actions.reassign')).toBe(
      'sensor:actions.reassign',
    )
  })
})

describe('sensorListFiltersOf', () => {
  it('offers the filter of a task contribution to a kind its inventory declares', () => {
    const entries = sensorListFiltersOf([probeInventoryModule(), probeTaskModule()])
    expect(entries).toEqual([
      { module: 'chore', kind: 'item', filter: probeItemContribution.sensorListFilter },
    ])
  })

  it('offers none for a kind the inventory does not declare', () => {
    const task = probeTaskModule()
    const misdeclared = {
      ...task,
      objectContributions: [{ ...probeItemContribution, kind: 'unlisted' } as ObjectContribution],
    }
    expect(sensorListFiltersOf([probeInventoryModule(), misdeclared])).toEqual([])
  })

  it('offers none for a task whose inventory is not among the manifests', () => {
    expect(sensorListFiltersOf([probeTaskModule()])).toEqual([])
  })
})
