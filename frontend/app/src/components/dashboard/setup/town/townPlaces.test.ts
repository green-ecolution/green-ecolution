import { describe, expect, it } from 'vitest'
import type { ModuleManifest } from '@green-ecolution/module-kit/modules/types'
import {
  probeKey,
  probeModule,
  probeSetupStep,
} from '@green-ecolution/module-kit/testing/probeManifest'
import de from '@/locales/de/dashboard.json'
import en from '@/locales/en/dashboard.json'
import { setupSteps } from '../setupSteps'
import { townModules, townPlaces, townSites } from './townPlaces'
import { depotAt, depotBuilding, shots, SITES } from './townPlan'

const withTown = (key: string) =>
  probeModule(key, { dashboard: { setupStep: probeSetupStep(key) } })

const withoutTown = (key: string) => {
  const { town: _town, ...step } = probeSetupStep(key)
  return probeModule(key, { dashboard: { setupStep: step } })
}

const stepsFor = (manifests: ModuleManifest[]) =>
  setupSteps({
    orgId: 'org-1',
    activeModules: manifests.length,
    totals: [],
    manifests,
    can: () => true,
  })

const lookup = (catalog: unknown, path: string) =>
  path
    .split('.')
    .reduce<unknown>((node, part) => (node as Record<string, unknown> | undefined)?.[part], catalog)

describe('townPlaces', () => {
  it('stands the station marker on the open plot and on the roof once the hall stands', () => {
    const open = townPlaces(stepsFor([]), []).station
    const built = townPlaces(
      stepsFor([]).map((step) => (step.key === 'station' ? { ...step, done: true } : step)),
      [],
    ).station

    expect(open?.anchor[1]).toBeGreaterThan(0)
    expect(open?.anchor[1]).toBeLessThan(depotBuilding.height / 2)
    expect(built?.anchor[1]).toBeGreaterThan(depotBuilding.height + depotBuilding.roofHeight)
    for (const anchor of [open?.anchor, built?.anchor]) {
      expect([anchor?.[0], anchor?.[2]]).toEqual([depotAt[0], depotAt[1]])
    }
  })

  it('gives the core steps their places from the core catalog', () => {
    const places = townPlaces(stepsFor([]), [])

    expect(Object.keys(places).sort()).toEqual(['modules', 'sensor', 'station', 'vehicle'])
    for (const place of Object.values(places)) {
      for (const key of [place?.placeKey ?? '', place?.textKey ?? '']) {
        const [namespace, path] = key.split(':')
        expect(namespace).toBe('dashboard')
        expect(lookup(de, path)).toEqual(expect.any(String))
        expect(lookup(en, path)).toEqual(expect.any(String))
      }
    }
  })

  it('takes the core shots from the town plan', () => {
    const places = townPlaces(stepsFor([]), [])

    expect(places.modules?.shot).toBe(shots.hall)
    expect(places.station?.shot).toBe(shots.depot)
    expect(places.vehicle?.shot).toBe(shots.vehicles)
    expect(places.sensor?.shot).toBe(shots.gateway)
  })

  it('names a module place by the keys of its manifest', () => {
    const places = townPlaces(stepsFor([withTown('alpha')]), [withTown('alpha')])

    expect(places['objects:alpha']).toMatchObject({
      placeKey: probeKey('town.place'),
      textKey: probeKey('town.placeText'),
    })
  })

  it('gives a module without a town contribution no place and no sites', () => {
    const manifests = [withoutTown('alpha'), withTown('beta')]
    const steps = stepsFor(manifests)

    expect(townPlaces(steps, manifests)['objects:alpha']).toBeUndefined()
    expect(townModules(steps, manifests).map(({ key }) => key)).toEqual(['beta'])
    expect(townSites(steps, manifests)).toEqual({ beta: SITES })
  })

  it('puts two modules on sites of their own and shares the sites between them', () => {
    const manifests = [withTown('alpha'), withTown('beta')]
    const steps = stepsFor(manifests)
    const sites = townSites(steps, manifests)
    const places = townPlaces(steps, manifests)
    const ground = (anchor: readonly number[] | undefined) => [anchor?.[0], anchor?.[2]]

    expect(sites.alpha.length + sites.beta.length).toBe(SITES.length)
    expect(Math.abs(sites.alpha.length - sites.beta.length)).toBeLessThanOrEqual(1)
    expect(sites.alpha.map(({ at }) => at)).toContainEqual(ground(places['objects:alpha']?.anchor))
    expect(sites.beta.map(({ at }) => at)).toContainEqual(ground(places['objects:beta']?.anchor))
    expect(places['objects:alpha']?.shot).not.toEqual(places['objects:beta']?.shot)
  })

  it('gives a single module every site', () => {
    const manifests = [withTown('alpha')]

    expect(townSites(stepsFor(manifests), manifests)).toEqual({ alpha: SITES })
  })
})
