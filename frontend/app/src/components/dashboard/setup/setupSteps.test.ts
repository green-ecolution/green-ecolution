import { describe, expect, it } from 'vitest'
import type { DashboardTotalResponse } from '@green-ecolution/backend-client'
import { probeKey, probeModule } from '@green-ecolution/module-kit/testing/probeManifest'
import type { ModuleManifest } from '@green-ecolution/module-kit/modules/types'
import { checklistVisible, setupPending, setupSteps, type SetupStep } from './setupSteps'

const withStep = (key: string, totalKind: string, permission: string): ModuleManifest =>
  probeModule(key, {
    dashboard: {
      setupStep: {
        titleKey: probeKey('target.label'),
        textKey: probeKey('detail.title'),
        actionKey: probeKey('detail.title'),
        link: { to: `/${key}/new` },
        totalKind,
        permission,
      },
    },
  })

const everything = () => true

const core = (kind: string, count: number): DashboardTotalResponse => ({
  module: null,
  kind,
  count,
})
const of = (module: string, kind: string, count: number): DashboardTotalResponse => ({
  module,
  kind,
  count,
})

/** What a caller with every read right gets on a fresh tenant. */
const fresh = [core('station', 0), core('vehicle', 0), core('sensor', 0), of('alpha', 'thing', 0)]

/** The same tenant, set up apart from the sensors. */
const setUp = [core('station', 1), core('vehicle', 1), core('sensor', 0), of('alpha', 'thing', 1)]

const stepsFor = (
  overrides: Partial<Parameters<typeof setupSteps>[0]> = {},
): Record<string, SetupStep> =>
  Object.fromEntries(
    setupSteps({
      orgId: 'org-1',
      activeModules: 1,
      totals: fresh,
      manifests: [withStep('alpha', 'thing', 'thing:create')],
      can: everything,
      ...overrides,
    }).map((step) => [step.key, step]),
  )

describe('setupSteps', () => {
  it('starts a fresh tenant with three open mandatory steps and an optional sensor', () => {
    const steps = Object.values(stepsFor())
    const mandatory = steps.filter(({ optional }) => !optional)

    expect(mandatory.map(({ key }) => key)).toEqual(['objects:alpha', 'station', 'vehicle'])
    expect(mandatory.filter(({ done }) => done)).toHaveLength(0)
    expect(stepsFor().sensor.optional).toBe(true)
  })

  it('lists the modules step only while no module is active', () => {
    const keys = (activeModules: number) => Object.keys(stepsFor({ activeModules, manifests: [] }))

    expect(keys(0)).toEqual(['modules', 'station', 'vehicle', 'sensor'])
    expect(keys(1)).toEqual(['station', 'vehicle', 'sensor'])
  })

  it('counts stations of a parent organization, which the totals already include', () => {
    expect(stepsFor({ totals: [core('station', 2)] }).station.done).toBe(true)
  })

  it('treats an absent total as not done and not known', () => {
    const steps = stepsFor({ totals: [of('alpha', 'thing', 0)] })
    expect(steps['objects:alpha']).toMatchObject({ done: false, known: true })
    expect(steps.vehicle).toMatchObject({ done: false, known: false })
    expect(steps.station).toMatchObject({ done: false, known: false })
  })

  it('looks up a module step among its own totals and a core step among the core ones', () => {
    const steps = stepsFor({ totals: [of('alpha', 'vehicle', 4), core('thing', 4)] })
    expect(steps.vehicle).toMatchObject({ done: false, known: false })
    expect(steps['objects:alpha']).toMatchObject({ done: false, known: false })
  })

  it('gives every module with a setup step its own step in manifest order', () => {
    const steps = setupSteps({
      orgId: 'org-1',
      activeModules: 2,
      totals: [of('alpha', 'thing', 3), of('beta', 'bin', 0)],
      manifests: [
        withStep('alpha', 'thing', 'thing:create'),
        withStep('beta', 'bin', 'bin:create'),
        probeModule('gamma'),
      ],
      can: everything,
    })

    expect(steps.map(({ key }) => key).slice(0, 2)).toEqual(['objects:alpha', 'objects:beta'])
    expect(steps[0]).toMatchObject({
      module: 'alpha',
      done: true,
      known: true,
      allowed: true,
      link: { to: '/alpha/new' },
      titleKey: probeKey('target.label'),
    })
    expect(steps[1]).toMatchObject({
      module: 'beta',
      done: false,
      known: true,
      link: { to: '/beta/new' },
    })
    expect(steps.some(({ module }) => module === 'gamma')).toBe(false)
  })

  it('marks a module step with an absent total as not known', () => {
    const steps = stepsFor({
      manifests: [withStep('alpha', 'thing', 'a:create'), withStep('beta', 'bin', 'b:create')],
      activeModules: 2,
      totals: [of('alpha', 'thing', 1)],
    })
    expect(steps['objects:alpha']).toMatchObject({ done: true, known: true })
    expect(steps['objects:beta']).toMatchObject({ done: false, known: false })
  })

  it('drops the link of a module step the caller may not create in', () => {
    const steps = stepsFor({
      manifests: [withStep('alpha', 'thing', 'a:create'), withStep('beta', 'bin', 'b:create')],
      activeModules: 2,
      can: (permission) => permission === 'b:create',
    })
    expect(steps['objects:alpha']).toMatchObject({ allowed: false, link: undefined })
    expect(steps['objects:beta'].link).toEqual({ to: '/beta/new' })
  })

  it('removes the link of a step without the right and marks it not allowed', () => {
    const steps = stepsFor({ can: (permission) => permission !== 'vehicle:create' })

    expect(steps.vehicle.allowed).toBe(false)
    expect(steps.vehicle.link).toBeUndefined()
    expect(steps.station.link).toEqual({
      to: '/settings/organization/$orgId/stations',
      params: { orgId: 'org-1' },
    })
  })
})

describe('checklistVisible', () => {
  it('is visible while a mandatory step is open and allowed', () => {
    expect(checklistVisible(Object.values(stepsFor()))).toBe(true)
  })

  it('disappears when every mandatory step is done, although no sensor exists', () => {
    expect(checklistVisible(Object.values(stepsFor({ totals: setUp })))).toBe(false)
  })

  it('is hidden for a caller who may do none of the open steps', () => {
    expect(checklistVisible(Object.values(stepsFor({ can: () => false })))).toBe(false)
  })

  it('ignores a right that only fits a finished step', () => {
    const steps = stepsFor({
      totals: [...fresh.filter(({ kind }) => kind !== 'station'), core('station', 1)],
      can: (permission) => permission === 'start_point:create',
    })
    expect(checklistVisible(Object.values(steps))).toBe(false)
  })

  it('does not open for a step whose total the caller may not read', () => {
    const steps = stepsFor({ totals: [of('alpha', 'thing', 1), core('sensor', 0)] })
    expect(checklistVisible(Object.values(steps))).toBe(false)
  })

  it('shows a step with an unknown total as open inside a visible checklist', () => {
    const steps = stepsFor({ totals: [of('alpha', 'thing', 0)] })
    expect(checklistVisible(Object.values(steps))).toBe(true)
    expect(steps.vehicle.done).toBe(false)
  })
})

describe('setupPending', () => {
  it('is pending while a step is known to be open', () => {
    expect(setupPending(Object.values(stepsFor({ can: () => false })))).toBe(true)
  })

  it('is not pending on a set-up tenant whose station and vehicle totals are unreadable', () => {
    const steps = stepsFor({ totals: [of('alpha', 'thing', 2)], can: () => false })
    expect(setupPending(Object.values(steps))).toBe(false)
  })
})
