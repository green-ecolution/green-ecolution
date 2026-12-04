import { Radio } from 'lucide-react'
import type {
  DashboardAttentionResponse,
  DashboardFigureResponse,
} from '@green-ecolution/backend-client'
import { planningManifests } from './planning'
import type { AttentionSlot, DashboardFigureSlot, I18nKey, ModuleManifest } from './types'

const coreFigures: Readonly<Record<string, DashboardFigureSlot>> = {
  sensor_offline: {
    labelKey: 'dashboard:figures.sensorOffline',
    icon: Radio,
    link: { to: '/sensors', search: { page: 1, view: 'activated', statuses: ['offline'] } },
  },
}

const sensorSlot = (reasonKey: I18nKey): AttentionSlot => ({
  icon: Radio,
  kindLabelKey: 'dashboard:attention.sensor',
  reasonKey,
  link: (sensorId) => ({ to: '/sensors/$sensorId', params: { sensorId } }),
})

const coreAttention: Readonly<Record<string, AttentionSlot>> = {
  sensor_offline: sensorSlot('dashboard:attention.sensorOffline'),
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

/**
 * A module words a core dashboard card only while it is the only active module
 * drawing on the map, or the only one planning. With several the card stands
 * for all of them and keeps the core text.
 */
export function cardDescriptionKeys(manifests: readonly ModuleManifest[]): {
  map: I18nKey | undefined
  plans: I18nKey | undefined
} {
  const maps = manifests.flatMap(({ map }) => (map ? [map] : []))
  const planners = planningManifests(manifests)
  return {
    map: maps.length === 1 ? maps[0].cardDescriptionKey : undefined,
    plans: planners.length === 1 ? planners[0].planning.cardDescriptionKey : undefined,
  }
}

/** Like the navigation: without a module drawing on the map or planning, these cards lead nowhere. */
export function coreCardsShown(manifests: readonly ModuleManifest[]): {
  map: boolean
  plans: boolean
} {
  return {
    map: manifests.some(({ map }) => !!map),
    plans: planningManifests(manifests).length > 0,
  }
}
