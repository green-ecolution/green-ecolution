import { describe, expect, it } from 'vitest'
import { z } from 'zod'
import { probeInventoryModule, probeModule, probeTaskModule } from '../testing/probeManifest'
import { interactiveLayerIdsFor, mapSearchSchemaFor } from './map'
import type { ModuleManifest, ModuleMap } from './types'

const probe = (key: string, map: Partial<ModuleMap> = {}): ModuleManifest => ({
  ...probeModule(key),
  map: {
    permissions: [],
    searchSchema: z.object({}),
    interactiveLayerIds: [],
    Overview: () => null,
    ...map,
  },
})

describe('mapSearchSchemaFor', () => {
  const withProbe = mapSearchSchemaFor([
    probe('probe', { searchSchema: z.object({ probeId: z.string().optional() }) }),
  ])

  it('accepts the search parameters a manifest contributes', () => {
    expect(withProbe.parse({ probeId: 'p-1' })).toMatchObject({ probeId: 'p-1' })
  })

  it('keeps the core parameters next to the module ones', () => {
    expect(
      withProbe.parse({ probeId: 'p-1', lat: 54.78, lng: 9.43, zoom: 15, sensorId: 's' }),
    ).toEqual({ probeId: 'p-1', lat: 54.78, lng: 9.43, zoom: 15, sensorId: 's' })
  })

  it('does not reject a parameter no schema knows', () => {
    expect(() => withProbe.parse({ probeId: 'p-1', unknown: 'x' })).not.toThrow()
  })

  it('ignores the parameters of a manifest it was not given', () => {
    expect(mapSearchSchemaFor([]).parse({ probeId: 'p-1' })).not.toHaveProperty('probeId')
  })

  it('keeps the map filters a task contributes under their dotted key', () => {
    const schema = mapSearchSchemaFor([probeInventoryModule(), probeTaskModule()])
    expect(schema.parse({ 'chore.status': ['late'], 'chore.crew': ['c-1'] })).toEqual({
      'chore.status': ['late'],
    })
  })

  it('drops a map filter value that is no list of strings', () => {
    const schema = mapSearchSchemaFor([probeTaskModule()])
    expect(schema.parse({ 'chore.status': 'late' })).toEqual({})
    expect(schema.parse({ 'chore.status': [1, 'late'] })).toEqual({})
  })
})

describe('interactiveLayerIdsFor', () => {
  it('collects the interactive layers of every given manifest', () => {
    expect(
      interactiveLayerIdsFor([
        probe('alpha', { interactiveLayerIds: ['alpha-points'] }),
        { ...probe('no-map'), map: undefined },
        probe('beta', { interactiveLayerIds: ['beta-fill', 'beta-line'] }),
      ]),
    ).toEqual(['alpha-points', 'beta-fill', 'beta-line'])
  })
})
