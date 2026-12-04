import type { DashboardLink, I18nKey, ModuleManifest } from '@/modules/types'

export type SetupStepKey = 'modules' | 'objects' | 'station' | 'vehicle' | 'sensor'

export interface SetupStep {
  key: SetupStepKey
  done: boolean
  optional: boolean
  /** Whether the caller may do the step in the current organization. */
  allowed: boolean
  titleKey: I18nKey
  textKey: I18nKey
  actionKey?: I18nKey
  link?: DashboardLink
}

interface SetupStepsInput {
  orgId: string | null
  activeModules: number
  /** Totals by kind; a kind the caller may not read is absent and counts as not done. */
  totals: ReadonlyMap<string, number>
  manifests: readonly ModuleManifest[]
  can: (permission: string) => boolean
}

const has = (totals: ReadonlyMap<string, number>, kind: string) => (totals.get(kind) ?? 0) > 0

function objectsStep({ totals, manifests, can }: SetupStepsInput): SetupStep {
  const modules = manifests.flatMap(({ dashboard }) =>
    dashboard?.setupStep ? [dashboard.setupStep] : [],
  )
  const open = modules.filter(({ totalKind }) => !has(totals, totalKind))
  const next = open.find(({ permission }) => can(permission)) ?? open[0]
  const single = modules.length === 1 ? modules[0] : undefined
  return {
    key: 'objects',
    done: modules.length > 0 && open.length === 0,
    optional: false,
    allowed: modules.some(({ permission }) => can(permission)),
    titleKey: single?.titleKey ?? 'dashboard:setup.objects.title',
    textKey: single?.textKey ?? 'dashboard:setup.objects.text',
    actionKey: single?.actionKey ?? 'dashboard:setup.objects.action',
    link: next && can(next.permission) ? next.link : undefined,
  }
}

export function setupSteps(input: SetupStepsInput): SetupStep[] {
  const { orgId, activeModules, totals, can } = input
  const steps: SetupStep[] = [
    {
      key: 'modules',
      done: activeModules > 0,
      optional: false,
      allowed: can('setting:update'),
      titleKey: 'dashboard:setup.modules.title',
      textKey: 'dashboard:setup.modules.text',
      actionKey: 'dashboard:setup.modules.action',
      link: orgId ? { to: '/settings/organization/$orgId/areas', params: { orgId } } : undefined,
    },
    objectsStep(input),
    {
      key: 'station',
      done: has(totals, 'station'),
      optional: false,
      allowed: can('start_point:create'),
      titleKey: 'dashboard:setup.station.title',
      textKey: 'dashboard:setup.station.text',
      actionKey: 'dashboard:setup.station.action',
      link: orgId ? { to: '/settings/organization/$orgId/stations', params: { orgId } } : undefined,
    },
    {
      key: 'vehicle',
      done: has(totals, 'vehicle'),
      optional: false,
      allowed: can('vehicle:create'),
      titleKey: 'dashboard:setup.vehicle.title',
      textKey: 'dashboard:setup.vehicle.text',
      actionKey: 'dashboard:setup.vehicle.action',
      link: { to: '/vehicles/new' },
    },
    {
      key: 'sensor',
      done: has(totals, 'sensor'),
      optional: true,
      allowed: can('sensor:create'),
      titleKey: 'dashboard:setup.sensor.title',
      textKey: 'dashboard:setup.sensor.text',
      actionKey: 'dashboard:setup.sensor.action',
      link: { to: '/sensors/new' },
    },
  ]
  return steps.map((step) => (step.allowed ? step : { ...step, link: undefined }))
}

export const mandatorySteps = (steps: readonly SetupStep[]) =>
  steps.filter(({ optional }) => !optional)

/** Some mandatory step is open and the caller may do at least one of the open ones. */
export function checklistVisible(steps: readonly SetupStep[]): boolean {
  const open = mandatorySteps(steps).filter(({ done }) => !done)
  return open.some(({ allowed }) => allowed)
}

export const setupPending = (steps: readonly SetupStep[]): boolean =>
  mandatorySteps(steps).some(({ done }) => !done)
