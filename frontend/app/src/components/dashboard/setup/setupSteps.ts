import type { DashboardTotalResponse } from '@green-ecolution/backend-client'
import type {
  DashboardLink,
  I18nKey,
  ModuleManifest,
} from '@green-ecolution/module-kit/modules/types'

export type SetupStepKey = 'modules' | 'station' | 'vehicle' | 'sensor' | `objects:${string}`

export const moduleStepKey = (module: string): SetupStepKey => `objects:${module}`

export interface SetupStep {
  key: SetupStepKey
  done: boolean
  /** False while a total the step depends on is absent, i.e. the caller may not read it. */
  known: boolean
  optional: boolean
  /** Whether the caller may do the step in the current organization. */
  allowed: boolean
  titleKey: I18nKey
  textKey: I18nKey
  actionKey?: I18nKey
  link?: DashboardLink
  /** Key of the module whose objects this step is about. */
  module?: string
}

interface SetupStepsInput {
  orgId: string | null
  activeModules: number
  /** A kind the caller may not read is absent; its step is not done and not known. */
  totals: readonly DashboardTotalResponse[]
  manifests: readonly ModuleManifest[]
  can: (permission: string) => boolean
}

/** `module` null looks up a core total, else one of that module's own. */
const totalOf = (
  totals: readonly DashboardTotalResponse[],
  module: string | null,
  kind: string,
): number | undefined =>
  totals.find((total) => (total.module ?? null) === module && total.kind === kind)?.count

const coreTotal = (totals: readonly DashboardTotalResponse[], kind: string) => {
  const count = totalOf(totals, null, kind)
  return { done: (count ?? 0) > 0, known: count !== undefined }
}

const moduleSteps = ({ totals, manifests, can }: SetupStepsInput): SetupStep[] =>
  manifests.flatMap(({ key, dashboard }) => {
    const step = dashboard?.setupStep
    if (!step) return []
    const count = totalOf(totals, key, step.totalKind)
    return [
      {
        key: moduleStepKey(key),
        module: key,
        done: (count ?? 0) > 0,
        known: count !== undefined,
        optional: false,
        allowed: can(step.permission),
        titleKey: step.titleKey,
        textKey: step.textKey,
        actionKey: step.actionKey,
        link: step.link,
      },
    ]
  })

export function setupSteps(input: SetupStepsInput): SetupStep[] {
  const { orgId, activeModules, totals, can } = input
  const modulesStep: SetupStep = {
    key: 'modules',
    done: false,
    known: true,
    optional: false,
    allowed: can('setting:update'),
    titleKey: 'dashboard:setup.modules.title',
    textKey: 'dashboard:setup.modules.text',
    actionKey: 'dashboard:setup.modules.action',
    link: orgId ? { to: '/settings/organization/$orgId/areas', params: { orgId } } : undefined,
  }
  const steps: SetupStep[] = [
    ...(activeModules === 0 ? [modulesStep] : []),
    ...moduleSteps(input),
    {
      key: 'station',
      ...coreTotal(totals, 'station'),
      optional: false,
      allowed: can('start_point:create'),
      titleKey: 'dashboard:setup.station.title',
      textKey: 'dashboard:setup.station.text',
      actionKey: 'dashboard:setup.station.action',
      link: orgId ? { to: '/settings/organization/$orgId/stations', params: { orgId } } : undefined,
    },
    {
      key: 'vehicle',
      ...coreTotal(totals, 'vehicle'),
      optional: false,
      allowed: can('vehicle:create'),
      titleKey: 'dashboard:setup.vehicle.title',
      textKey: 'dashboard:setup.vehicle.text',
      actionKey: 'dashboard:setup.vehicle.action',
      link: { to: '/vehicles/new' },
    },
    {
      key: 'sensor',
      ...coreTotal(totals, 'sensor'),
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

/** A step whose state is unknown counts neither as done nor as open. */
const openSteps = (steps: readonly SetupStep[]) =>
  mandatorySteps(steps).filter(({ done, known }) => known && !done)

/** Some mandatory step is known to be open and the caller may do at least one of those. */
export const checklistVisible = (steps: readonly SetupStep[]): boolean =>
  openSteps(steps).some(({ allowed }) => allowed)

export const setupPending = (steps: readonly SetupStep[]): boolean => openSteps(steps).length > 0
