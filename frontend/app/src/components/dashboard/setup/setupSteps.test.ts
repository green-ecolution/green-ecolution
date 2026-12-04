import { describe, expect, it } from 'vitest'
import { probeKey, probeModule } from '@/test/probeManifest'
import type { ModuleManifest } from '@/modules/types'
import { checklistVisible, setupSteps, type SetupStep } from './setupSteps'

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

const stepsFor = (
  overrides: Partial<Parameters<typeof setupSteps>[0]> = {},
): Record<string, SetupStep> =>
  Object.fromEntries(
    setupSteps({
      orgId: 'org-1',
      activeModules: 1,
      totals: new Map(),
      manifests: [withStep('alpha', 'thing', 'thing:create')],
      can: everything,
      ...overrides,
    }).map((step) => [step.key, step]),
  )

describe('setupSteps', () => {
  it('starts a fresh tenant with one of four mandatory steps done', () => {
    const steps = Object.values(stepsFor())
    const mandatory = steps.filter(({ optional }) => !optional)

    expect(mandatory).toHaveLength(4)
    expect(mandatory.filter(({ done }) => done)).toHaveLength(1)
    expect(stepsFor().sensor.optional).toBe(true)
  })

  it('counts stations of a parent organization, which the totals already include', () => {
    expect(stepsFor({ totals: new Map([['station', 2]]) }).station.done).toBe(true)
  })

  it('treats an absent total as not done', () => {
    expect(stepsFor({ totals: new Map([['thing', 0]]) }).objects.done).toBe(false)
    expect(stepsFor().vehicle.done).toBe(false)
  })

  it('finishes the objects step only when every active module with a step has objects', () => {
    const manifests = [
      withStep('alpha', 'thing', 'thing:create'),
      withStep('beta', 'bin', 'bin:create'),
    ]
    const base = { manifests, activeModules: 2 }

    expect(stepsFor({ ...base, totals: new Map([['thing', 3]]) }).objects.done).toBe(false)
    expect(
      stepsFor({
        ...base,
        totals: new Map([
          ['thing', 3],
          ['bin', 1],
        ]),
      }).objects.done,
    ).toBe(true)
  })

  it('takes the texts of the single module, else neutral core texts', () => {
    expect(stepsFor().objects.titleKey).toBe(probeKey('target.label'))
    const two = stepsFor({
      manifests: [withStep('alpha', 'thing', 'a:create'), withStep('beta', 'bin', 'b:create')],
      activeModules: 2,
    })
    expect(two.objects.titleKey).toBe('dashboard:setup.objects.title')
  })

  it('links the objects step to the first open module the caller may create in', () => {
    const steps = stepsFor({
      manifests: [withStep('alpha', 'thing', 'a:create'), withStep('beta', 'bin', 'b:create')],
      activeModules: 2,
      totals: new Map([['thing', 1]]),
      can: (permission) => permission === 'b:create',
    })
    expect(steps.objects.link).toEqual({ to: '/beta/new' })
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
  const done = new Map([
    ['station', 1],
    ['vehicle', 1],
    ['thing', 1],
  ])

  it('is visible while a mandatory step is open and allowed', () => {
    expect(checklistVisible(Object.values(stepsFor()))).toBe(true)
  })

  it('disappears when every mandatory step is done, although no sensor exists', () => {
    expect(checklistVisible(Object.values(stepsFor({ totals: done })))).toBe(false)
  })

  it('is hidden for a caller who may do none of the open steps', () => {
    expect(checklistVisible(Object.values(stepsFor({ can: () => false })))).toBe(false)
  })

  it('ignores a right that only fits a finished step', () => {
    const steps = stepsFor({
      totals: new Map([['station', 1]]),
      can: (permission) => permission === 'start_point:create',
    })
    expect(checklistVisible(Object.values(steps))).toBe(false)
  })
})
