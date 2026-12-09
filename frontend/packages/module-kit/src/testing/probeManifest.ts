import { createElement } from 'react'
import type { i18n as I18n } from 'i18next'
import { validateCapacityAmount, type ValidationIssue } from '@green-ecolution/domain-wasm'
import type { Action, Permission, Resource } from '../lib/auth/permissions'
import type { TownModuleParts, TownPlaceKind } from '../components/town/types'
import { API_BASE } from './api'
import type {
  I18nKey,
  ModuleCapacityKind,
  ModuleDashboard,
  ModuleManifest,
  ModuleSensorListFilter,
  ModuleTown,
} from '../modules/types'
import { defineObjectContribution } from '../modules/defineObjectContribution'

/**
 * Probe modules stand in for real ones in core tests: the core must work with
 * whatever module a build ships, so its tests never lean on a real module.
 */
export const PROBE_NAMESPACE = 'probe'

const capacityTexts = (noun: string, field: string, action: string, demand: string) => ({
  label: noun,
  vehicleField: field,
  unit: 'Liter',
  stationAction: action,
  demand,
  transporter: `${field} des Fahrzeugs`,
  transporterUnused: `Bleibt leer, nur der Anhänger führt ${noun}`,
  transporterUsedFormLabel: `${field} des Fahrzeugs mitnutzen`,
  transporterUsedHint: `Abwählen, wenn nur der Anhänger ${noun} mitführt.`,
})

const resourceTexts = (plural: string, singular: string, description: string) => ({
  label: plural,
  pluralNoun: plural,
  singular,
  description,
  hint: {
    read: `${plural} einsehen`,
    create: `${singular} erfassen`,
    update: `${singular} ändern`,
    delete: `${singular} entfernen`,
  },
})

export const probeCatalog = {
  label: 'Probe',
  description: 'Prüfmodul für Tests',
  alpha: { label: 'Alpha', description: 'Erstes Prüfmodul' },
  beta: { label: 'Beta', description: 'Zweites Prüfmodul' },
  stock: { label: 'Bestand', description: 'Prüfmodul für einen Bestand', item: 'Posten' },
  chore: {
    label: 'Aufgabe',
    description: 'Prüfmodul für eine Aufgabe auf dem Bestand',
    filter: { status: 'Status der Aufgabe', crew: 'Trupp' },
    sort: { due: 'Fälligkeit' },
    status: { ok: 'In Ordnung', late: 'Überfällig', unknown: 'Unbekannt' },
    coloring: 'Aufgabenstatus',
  },
  planning: {
    stopsLabel: 'Prüfstopps',
    stopCountLabel: 'Anzahl der Prüfstopps',
    stopCount_one: '{count} Prüfstopp',
    stopCount_other: '{count} Prüfstopps',
    plansLabel: 'Prüfpläne',
  },
  statistics: {
    thing: { label: 'Dinge gesamt', chartLabel: 'Dinge' },
    group: { label: 'Dinggruppen', chartLabel: 'Gruppen', subtitle: 'Verwaltete Dinggruppen' },
    hero: {
      viewAllLink: 'Alle Dinggruppen ansehen',
      managedIn: 'in {count} Dinggruppen verwaltet',
    },
  },
  target: {
    label: 'Prüfobjekt',
    activateConflict: 'Sensor ist bereits einem Prüfobjekt zugeordnet.',
    reassignConflict: 'Das Prüfobjekt ist bereits einem anderen Sensor zugeordnet.',
    reassignFailed: 'Prüfobjektwechsel fehlgeschlagen.',
    reassignAction: 'Anderes Prüfobjekt zuweisen',
    removeLinkAction: 'Prüfobjektverknüpfung aufheben',
  },
  roleTemplate: 'Prüfplanung',
  town: {
    place: 'Prüfplatz',
    placeText: 'Hier stehen die Dinge der Prüfung.',
    announce: 'Die Prüfung zieht in die Stadt.',
    done: 'Die Dinge stehen.',
  },
  detail: { title: 'Ding: {number}' },
  attention: {
    title: 'Ding {label}',
    state: 'Zu trocken',
    stateCritical: 'Sehr trocken',
    stateWarning: 'Leicht trocken',
  },
  nav: { things: 'Dinge', groups: 'Dinggruppen', report: 'Bericht', boxes: 'Kisten' },
  resource: {
    thing: resourceTexts('Dinge', 'Ding', 'Dinge & Orte'),
    probe_plan: resourceTexts('Prüfpläne', 'Prüfplan', 'Planung & Touren'),
  },
  capacity: {
    liquid: capacityTexts(
      'Flüssigkeit',
      'Flüssigkeitstank',
      'Flüssigkeit auffüllen',
      'Flüssigkeitsbedarf',
    ),
    bulk: capacityTexts('Schüttgut', 'Schüttgutraum', 'Schüttgut entladen', 'Schüttgutbedarf'),
  },
}

export const probeKey = (key: string): I18nKey => `${PROBE_NAMESPACE}:${key}` as I18nKey

/** A resource no build declares; the cast stands in for a module's own augmentation. */
export const probeResource = (key: string): Resource => key as Resource

export const probePermission = (resource: string, action: Action): Permission =>
  `${resource}:${action}` as Permission

export function registerProbeCatalog(instance: I18n): void {
  for (const lng of ['de', 'en']) {
    instance.addResourceBundle(lng, PROBE_NAMESPACE, probeCatalog, true, true)
  }
}

export function probeCapacity(kind: 'liquid' | 'bulk'): ModuleCapacityKind {
  const text = (name: keyof ReturnType<typeof capacityTexts>) =>
    probeKey(`capacity.${kind}.${name}`)
  return {
    kind,
    icon: () => null,
    validate: (amount) => validateCapacityAmount(amount) as ValidationIssue | null,
    texts: {
      label: text('label'),
      vehicleField: text('vehicleField'),
      unit: text('unit'),
      stationAction: text('stationAction'),
      demand: text('demand'),
      transporter: text('transporter'),
      transporterUnused: text('transporterUnused'),
      transporterUsedFormLabel: text('transporterUsedFormLabel'),
      transporterUsedHint: text('transporterUsedHint'),
    },
  }
}

export function probeModule(key: string, overrides: Partial<ModuleManifest> = {}): ModuleManifest {
  return {
    key,
    kind: { type: 'task' },
    order: 0,
    labelKey: probeKey('label'),
    icon: () => null,
    descriptionKey: probeKey('description'),
    i18n: { namespaces: [], load: () => Promise.resolve({}) },
    ...overrides,
  }
}

/** Inventory module `stock`, for tests of the kind groups; not registered anywhere, a test opts in. */
export const probeInventoryModule = (): ModuleManifest =>
  probeModule('stock', {
    kind: { type: 'inventory' },
    labelKey: probeKey('stock.label'),
    descriptionKey: probeKey('stock.description'),
    objects: probeStockObjects,
  })

export type ChoreStatus = 'ok' | 'late' | 'unknown'

export interface ChoreState {
  status: ChoreStatus
}

export const probeSensorListFilter: ModuleSensorListFilter = {
  param: 'chore.late',
  Control: ({ value, onChange }) =>
    createElement(
      'button',
      { type: 'button', onClick: () => onChange([...value, 'late']) },
      'chore-sensor-filter',
    ),
  Chips: ({ value }) =>
    value.map((entry) => createElement('span', { key: entry }, `chip-${entry}`)),
  sensorIds: (value) => ({
    queryKey: ['chore', 'sensor-ids', value],
    queryFn: () => Promise.resolve(['s-1']),
  }),
}

const choreText = ({ state }: { state?: ChoreState }) =>
  createElement('span', null, `chore:${state?.status ?? 'unknown'}`)

const choreLine = ({ state }: { state?: ChoreState }) =>
  state ? createElement('span', null, `chore-line:${state.status}`) : null

const choreStates = (init: RequestInit, query: string, key: unknown[]) => ({
  queryKey: key,
  queryFn: async (): Promise<Record<string, ChoreState>> => {
    const response = await fetch(`${API_BASE}/v1/chore/items/states${query}`, init)
    if (!response.ok) throw new Error(`states answered ${response.status}`)
    return (await response.json()) as Record<string, ChoreState>
  },
})

/** What the task `chore` adds to the `item` kind of `stock`. */
export const probeItemContribution = defineObjectContribution<ChoreState>({
  kind: 'item',
  statesByIds: (ids) =>
    choreStates(
      {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ ids }),
      },
      '',
      ['chore', 'item-states', 'ids', ids],
    ),
  statesInBbox: (bbox) =>
    choreStates({}, `?bbox=${encodeURIComponent(bbox)}`, ['chore', 'item-states', 'bbox', bbox]),
  Badge: choreText,
  DetailSection: ({ state }) => choreText({ state }),
  PickerLine: choreText,
  ListLine: choreLine,
  SensorLine: choreText,
  sensorListFilter: probeSensorListFilter,
  filters: [
    {
      name: 'status',
      labelKey: probeKey('chore.filter.status'),
      options: [
        { value: 'ok', labelKey: probeKey('chore.status.ok') },
        { value: 'late', labelKey: probeKey('chore.status.late') },
        { value: 'unknown', labelKey: probeKey('chore.status.unknown') },
      ],
    },
    {
      name: 'crew',
      labelKey: probeKey('chore.filter.crew'),
      Control: ({ value, onChange, label }) =>
        createElement(
          'button',
          { type: 'button', title: label, onClick: () => onChange([...value, 'c-1']) },
          'chore-crew-filter',
        ),
      Chips: ({ value }) =>
        value.map((entry) => createElement('span', { key: entry }, `crew-${entry}`)),
    },
  ],
  sorts: [{ name: 'due', labelKey: probeKey('chore.sort.due') }],
  mapFilters: ['status'],
  invalidates: [['chore', 'crews']],
  MapLayer: ({ bbox, ids, beforeId }) =>
    createElement(
      'span',
      { 'data-map-layer': 'chore' },
      `chore-layer:${bbox ?? ''}:${(ids ?? []).join(',')}:before-${beforeId ?? ''}`,
    ),
  coloring: {
    labelKey: probeKey('chore.coloring'),
    toValue: (state) => state?.status ?? 'unknown',
    coloring: {
      property: 'choreStatus',
      fallback: '#9ca3af',
      groups: [
        [
          { value: 'ok', color: '#22c55e', labelKey: probeKey('chore.status.ok') },
          { value: 'late', color: '#ef4444', labelKey: probeKey('chore.status.late') },
          { value: 'unknown', color: '#9ca3af', labelKey: probeKey('chore.status.unknown') },
        ],
      ],
    },
  },
})

/** Inventory module `stock` offering the object kind `item`. */
export const probeStockObjects = [
  { kind: 'item', labelKey: probeKey('stock.item'), icon: () => null },
]

/** Task module `chore` building on `stock`. */
export const probeTaskModule = (): ModuleManifest =>
  probeModule('chore', {
    kind: { type: 'task', buildsOn: 'stock' },
    labelKey: probeKey('chore.label'),
    descriptionKey: probeKey('chore.description'),
    objectContributions: [probeItemContribution],
  })

/** `alpha` owns the liquid kind, `beta` the bulk kind; for core code that looks a kind's owner up in the registry. */
export function probeCapacityModules(): ModuleManifest[] {
  return [
    probeModule('alpha', {
      labelKey: probeKey('alpha.label'),
      capacities: [probeCapacity('liquid')],
    }),
    probeModule('beta', { labelKey: probeKey('beta.label'), capacities: [probeCapacity('bulk')] }),
  ]
}

/** Declares a greenspaces resource `thing` and an operations resource `probe_plan`. */
export function probeResourcesModule(key = 'alpha'): ModuleManifest {
  return probeModule(key, {
    resources: [
      { key: probeResource('thing'), area: 'greenspaces', textsKey: probeKey('resource.thing') },
      {
        key: probeResource('probe_plan'),
        area: 'operations',
        textsKey: probeKey('resource.probe_plan'),
      },
    ],
  })
}

const probeTownParts: TownModuleParts = {
  Objects: () => null,
  Truck: () => null,
  Work: () => null,
}

const probeObjectsOnly: TownModuleParts = { Objects: () => null }

export const probeTown: ModuleTown = {
  placeKey: probeKey('town.place'),
  placeTextKey: probeKey('town.placeText'),
  announceKey: probeKey('town.announce'),
  doneKey: probeKey('town.done'),
  load: () => Promise.resolve(probeTownParts),
}

/** A town contribution asking for `place`; without a vehicle it brings neither `Truck` nor `Work`. */
export function probeTownOf(place: TownPlaceKind, { vehicle = true } = {}): ModuleTown {
  const parts = vehicle ? probeTownParts : probeObjectsOnly
  return { ...probeTown, place, load: () => Promise.resolve(parts) }
}

/** A setup step for the module `key` whose objects are counted as `thing` and that has a place in the town. */
export function probeSetupStep(key: string): NonNullable<ModuleDashboard['setupStep']> {
  return {
    titleKey: probeKey('target.label'),
    textKey: probeKey('detail.title'),
    actionKey: probeKey('detail.title'),
    link: { to: `/${key}/new` },
    totalKind: 'thing',
    permission: 'thing:create',
    town: probeTown,
  }
}
