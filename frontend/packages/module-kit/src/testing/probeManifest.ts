import type { i18n as I18n } from 'i18next'
import { validateCapacityAmount, type ValidationIssue } from '@green-ecolution/domain-wasm'
import type { Action, Permission, Resource } from '../lib/auth/permissions'
import type { TownModuleParts, TownPlaceKind } from '../components/town/types'
import type {
  I18nKey,
  ModuleCapacityKind,
  ModuleDashboard,
  ModuleManifest,
  ModuleTown,
} from '../modules/types'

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
  stock: { label: 'Bestand', description: 'Prüfmodul für einen Bestand' },
  chore: { label: 'Aufgabe', description: 'Prüfmodul für eine Aufgabe auf dem Bestand' },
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
  })

/** Task module `chore` building on `stock`. */
export const probeTaskModule = (): ModuleManifest =>
  probeModule('chore', {
    kind: { type: 'task', buildsOn: 'stock' },
    labelKey: probeKey('chore.label'),
    descriptionKey: probeKey('chore.description'),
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
