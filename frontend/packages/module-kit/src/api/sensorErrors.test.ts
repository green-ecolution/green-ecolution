import { describe, expect, it } from 'vitest'
import { probeKey } from '../testing/probeManifest'
import { probeTarget } from '../testing/targetManifest'
import { mapActivateError, mapReassignError, mapDeactivateError } from './sensorErrors'

const responseError = (status: number) => new Response(null, { status })

describe('sensorErrors', () => {
  it('maps 404 on activate', () => {
    expect(mapActivateError(responseError(404))).toMatch(/existiert nicht/i)
  })
  it('maps 409 on activate', () => {
    expect(mapActivateError(responseError(409))).toMatch(/bereits/i)
  })
  it('maps 409 on reassign to a target conflict', () => {
    expect(mapReassignError(responseError(409))).toBe(
      'Das Objekt ist bereits einem anderen Sensor zugeordnet.',
    )
  })
  it('lets the target module word the conflicts', () => {
    const thing = probeTarget('probe', 'thing', {
      texts: {
        activateConflict: probeKey('target.activateConflict'),
        reassignConflict: probeKey('target.reassignConflict'),
        reassignFailed: probeKey('target.reassignFailed'),
      },
    })
    expect(mapActivateError(responseError(409), thing)).toBe(
      'Sensor ist bereits einem Prüfobjekt zugeordnet.',
    )
    expect(mapReassignError(responseError(409), thing)).toBe(
      'Das Prüfobjekt ist bereits einem anderen Sensor zugeordnet.',
    )
    expect(mapReassignError(new Error('boom'), thing)).toBe('Prüfobjektwechsel fehlgeschlagen.')
  })
  it('keeps the core wording for a text the target module leaves out', () => {
    const thing = probeTarget('probe', 'thing')
    expect(mapReassignError(responseError(409), thing)).toBe(
      'Das Objekt ist bereits einem anderen Sensor zugeordnet.',
    )
  })
  it('names the organization mismatch on activate and reassign', () => {
    expect(mapActivateError(responseError(422))).toMatch(/Organisation/i)
    expect(mapReassignError(responseError(422))).toMatch(/Organisation/i)
  })
  it('maps unknown errors generically on deactivate', () => {
    expect(mapDeactivateError(new Error('boom'))).toMatch(/fehlgeschlagen/i)
  })
})
