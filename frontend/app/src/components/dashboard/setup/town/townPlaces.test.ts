import { describe, expect, it } from 'vitest'
import { pointAlong } from '@green-ecolution/module-kit/components/town/path'
import type { ModuleManifest, ModuleTown } from '@green-ecolution/module-kit/modules/types'
import {
  probeKey,
  probeModule,
  probeSetupStep,
  probeTownOf,
} from '@green-ecolution/module-kit/testing/probeManifest'
import de from '@/locales/de/dashboard.json'
import en from '@/locales/en/dashboard.json'
import { setupSteps } from '../setupSteps'
import { dealGround } from './sites'
import { townGrounds, townModules, townPlaces } from './townPlaces'
import {
  depotAt,
  depotBuilding,
  parkingBays,
  PLOTS,
  POSTS,
  shots,
  SITES,
  tourPath,
} from './townPlan'

const withTown = (key: string, town?: ModuleTown) =>
  probeModule(key, {
    dashboard: { setupStep: { ...probeSetupStep(key), ...(town && { town }) } },
  })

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

  it('stands the vehicle marker between the gate and the first bay in use', () => {
    const [gateX, gateZ] = tourPath[0]
    for (const bay of [parkingBays[0], parkingBays[1]]) {
      const anchor = townPlaces(stepsFor([]), [], bay).vehicle?.anchor
      expect([anchor?.[0], anchor?.[2]]).toEqual([(gateX + bay.at[0]) / 2, (gateZ + bay.at[1]) / 2])
    }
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
    expect(Object.keys(townGrounds(steps, manifests))).toEqual(['beta'])
  })

  it('puts two modules on sites of their own and shares the sites between them', () => {
    const manifests = [withTown('alpha'), withTown('beta')]
    const steps = stepsFor(manifests)
    const grounds = townGrounds(steps, manifests)
    const sites = { alpha: grounds.alpha.sites, beta: grounds.beta.sites }
    const places = townPlaces(steps, manifests)
    const ground = (anchor: readonly number[] | undefined) => [anchor?.[0], anchor?.[2]]

    expect(sites.alpha.length + sites.beta.length).toBe(8)
    expect(Math.abs(sites.alpha.length - sites.beta.length)).toBeLessThanOrEqual(1)
    expect(sites.alpha.map(({ at }) => at)).toContainEqual(ground(places['objects:alpha']?.anchor))
    expect(sites.beta.map(({ at }) => at)).toContainEqual(ground(places['objects:beta']?.anchor))
    expect(places['objects:alpha']?.shot).not.toEqual(places['objects:beta']?.shot)
  })

  it('deals a single module the sites of one module', () => {
    const manifests = [withTown('alpha')]

    expect(townGrounds(stepsFor(manifests), manifests)).toEqual(
      dealGround([{ key: 'alpha', place: 'kerb' }]),
    )
  })

  it('deals every module the ground of the kind its manifest asks for, kerb without one', () => {
    const manifests = [
      withTown('alpha'),
      withTown('beta', probeTownOf('plot')),
      withTown('gamma', probeTownOf('line', { vehicle: false })),
      withTown('delta', probeTownOf('kerb')),
    ]
    const grounds = townGrounds(stepsFor(manifests), manifests)

    expect(grounds).toEqual(
      dealGround([
        { key: 'alpha', place: 'kerb' },
        { key: 'beta', place: 'plot' },
        { key: 'gamma', place: 'line' },
        { key: 'delta', place: 'kerb' },
      ]),
    )
    expect(grounds.beta.plot).toBe(PLOTS[0])
    expect(grounds.gamma.line).toEqual({ path: tourPath, posts: POSTS })
  })

  const groundOf = (anchor: readonly number[] | undefined) => [anchor?.[0], anchor?.[2]]

  it('stands the marker of a plot module over the middle of its plot', () => {
    const manifests = [withTown('alpha'), withTown('beta', probeTownOf('plot'))]
    const place = townPlaces(stepsFor(manifests), manifests)['objects:beta']

    expect(groundOf(place?.anchor)).toEqual([...PLOTS[0].at])
    expect(place?.anchor[1]).toBeGreaterThan(0)
    expect([place?.shot.at[0], place?.shot.at[2]]).toEqual([...PLOTS[0].at])
  })

  it('stands the marker of a line module on the middle one of its posts and looks there', () => {
    const manifests = [withTown('alpha', probeTownOf('line', { vehicle: false }))]
    const place = townPlaces(stepsFor(manifests), manifests)['objects:alpha']
    const middle = POSTS[Math.floor((POSTS.length - 1) / 2)]

    expect(groundOf(place?.anchor)).toEqual([...middle])
    expect([place?.shot.at[0], place?.shot.at[2]]).toEqual([...middle])
  })

  it('stands the marker of a line module without posts over the middle of the road', () => {
    const keys = Array.from({ length: POSTS.length + 1 }, (_, index) => `line${index}`)
    const manifests = keys.map((key) => withTown(key, probeTownOf('line')))
    const last = keys[keys.length - 1]
    const grounds = townGrounds(stepsFor(manifests), manifests)
    const place = townPlaces(stepsFor(manifests), manifests)[`objects:${last}`]

    expect(grounds[last].line?.posts).toEqual([])
    expect(groundOf(place?.anchor)).toEqual([...pointAlong(tourPath, 0.5).at])
  })

  it('gives a module that found no ground of its kind no place', () => {
    const plots = Array.from({ length: PLOTS.length + 1 }, (_, index) => `plot${index}`)
    const kerbs = Array.from({ length: SITES.length + 1 }, (_, index) => `kerb${index}`)
    const manifests = [
      ...plots.map((key) => withTown(key, probeTownOf('plot'))),
      ...kerbs.map((key) => withTown(key)),
    ]
    const places = townPlaces(stepsFor(manifests), manifests)

    expect(places[`objects:${plots[PLOTS.length]}`]).toBeUndefined()
    expect(places[`objects:${kerbs[SITES.length]}`]).toBeUndefined()
    expect(places[`objects:${plots[0]}`]).toBeDefined()
    expect(places[`objects:${kerbs[0]}`]).toBeDefined()
  })
})
