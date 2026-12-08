import { describe, expect, it } from 'vitest'
import { mapActivateError, mapReassignError } from '@green-ecolution/module-kit/api/sensorErrors'
import { getI18n } from '@green-ecolution/module-kit/lib/i18n/instance'
import { treesRoots } from './api/roots'
import { treesManifest } from './manifest'
import { treeSensorTarget } from './sensorTargets'

describe('treeSensorTarget', () => {
  it('is the trees module’s only sensor target and refreshes the trees', () => {
    expect(treesManifest.targets).toEqual([treeSensorTarget])
    expect(treeSensorTarget.kind).toBe('tree')
    expect(treeSensorTarget.labelKey).toBe('trees:sensor.target.tree')
    expect(treeSensorTarget.invalidate).toEqual(treesRoots.tree)
  })

  it('brings no sensor list filter of its own, the clusters are a task’s', () => {
    expect(treeSensorTarget.listFilter).toBeUndefined()
  })
})

describe('tree target wording in the core sensor flows', () => {
  const responseError = (status: number) => new Response(null, { status })

  it('words the sensor actions for a tree', () => {
    const t = getI18n().t
    const texts = treeSensorTarget.texts!
    expect(t(treeSensorTarget.labelKey)).toBe('Baum')
    expect(t(texts.reassignAction!)).toBe('Anderen Baum zuweisen')
    expect(t(texts.removeLinkAction!)).toBe('Baumverknüpfung aufheben')
  })

  it('words the link conflicts for a tree', () => {
    expect(mapActivateError(responseError(409), treeSensorTarget)).toBe(
      'Sensor ist bereits einem Baum zugeordnet.',
    )
    expect(mapReassignError(responseError(409), treeSensorTarget)).toBe(
      'Der Baum ist bereits einem anderen Sensor zugeordnet.',
    )
    expect(mapReassignError(new Error('boom'), treeSensorTarget)).toBe(
      'Baumwechsel fehlgeschlagen. Bitte erneut versuchen.',
    )
  })
})
