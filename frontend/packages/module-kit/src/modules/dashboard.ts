import { Radio } from 'lucide-react'
import type {
  DashboardAttentionResponse,
  DashboardFigureResponse,
} from '@green-ecolution/backend-client'
import type { AttentionSlot, DashboardFigureSlot, I18nKey, ModuleManifest } from './types'

const coreFigures: Readonly<Record<string, DashboardFigureSlot>> = {
  sensor_offline: {
    labelKey: 'dashboard:figures.sensorOffline',
    link: { to: '/sensors', search: { page: 1, view: 'activated', statuses: ['offline'] } },
  },
}

const sensorSlot = (reasonKey: I18nKey): AttentionSlot => ({
  icon: Radio,
  kindLabelKey: 'dashboard:attention.sensor',
  reasonKey,
  link: (sensorId) => ({ to: '/sensors/$sensorId', params: { sensorId } }),
})

const HOURS_SHOWN_AS_DAYS = 48

const silence = ({
  hours = 0,
}: Readonly<Record<string, number>>): Record<string, string | number> =>
  hours >= HOURS_SHOWN_AS_DAYS
    ? { context: 'days', count: Math.floor(hours / 24) }
    : { count: hours }

const coreAttention: Readonly<Record<string, AttentionSlot>> = {
  sensor_offline: { ...sensorSlot('dashboard:attention.sensorOffline'), reasonOptions: silence },
  sensor_never_reported: sensorSlot('dashboard:attention.sensorNeverReported'),
  sensor_suspect: sensorSlot('dashboard:attention.sensorSuspect'),
}

// Own entries only: a kind like `constructor` must not resolve to Object.prototype.
const own = <T>(slots: Readonly<Record<string, T>> | undefined, key: string): T | undefined =>
  Object.entries(slots ?? {}).find(([name]) => name === key)?.[1]

export function figureSlotFor(
  manifests: readonly ModuleManifest[],
  row: DashboardFigureResponse,
): DashboardFigureSlot | undefined {
  const slots = row.module
    ? manifests.find(({ key }) => key === row.module)?.dashboard?.figures
    : coreFigures
  return own(slots, row.kind)
}

export function attentionSlotFor(
  manifests: readonly ModuleManifest[],
  row: DashboardAttentionResponse,
): AttentionSlot | undefined {
  const slots = row.module
    ? manifests.find(({ key }) => key === row.module)?.dashboard?.attention
    : coreAttention
  return own(slots, row.reasonCode)
}

/** Core sensor rows carry an EUI string instead of a target. */
export function attentionTargetId(row: DashboardAttentionResponse): string | undefined {
  return row.target?.id ?? row.sensorId ?? undefined
}
