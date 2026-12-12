import type { ComponentType, ReactNode } from 'react'
import type { QueryClient, QueryKey, UseQueryOptions } from '@tanstack/react-query'
import type { z } from 'zod'
import type { MapColoring } from '../components/map-gl/coloring'
import type { ValidationIssue } from '@green-ecolution/domain-wasm'
import type {
  PlanInListResponse,
  SeverityResponse,
  PlanResponse,
  SensorResponse,
  StopOutcomeDto,
  TargetRefDto,
} from '@green-ecolution/backend-client'
import type { GeolocationFix, GeolocationStatus } from '../hooks/useGeolocation'
import type { PermissionRequirement, Resource } from '../lib/auth/permissions'
import type { AreaGroup } from '../lib/auth/permissionAreas'
import type { ParseKeys } from 'i18next'
import type { AllNamespaces, Language } from '../lib/i18n/languages'
import type { TownModuleParts, TownPlaceKind } from '../components/town/types'

export type I18nKey = ParseKeys<AllNamespaces>

export interface ModuleI18n {
  namespaces: readonly string[]
  load: (lng: Language) => Promise<Record<string, object>>
}

export type NavSectionKey = 'greenspaces' | 'assets' | 'planning' | 'analysis'

export interface ModuleNavLink {
  key: string
  to: string
  labelKey: I18nKey
  icon: ComponentType<{ className?: string }>
}

export interface ModuleNav {
  links: readonly (ModuleNavLink & { section: NavSectionKey })[]
}

export interface ModuleResource {
  key: Resource
  area: AreaGroup
  /** Prefix of the resource's `label`, `pluralNoun`, `singular`, `description` and `hint.<action>` keys. */
  textsKey: string
}

export interface StatisticCompanionTexts {
  /** The line under the hero's count; receives `{count}`, the companion's count. */
  companionKey: I18nKey
  linkLabelKey: I18nKey
}

export interface ModuleStatistic {
  icon: ComponentType<{ className?: string }>
  labelKey: I18nKey
  chartLabelKey?: I18nKey
  subtitleKey?: I18nKey
  to?: string
  /**
   * Features the statistic as the large card. `companionKind` pairs it with a count of the same
   * module, worded by the hero; a statistic of another module joins it through `companionOf`.
   */
  hero?:
    | { companionKind?: never; companionKey?: never; linkLabelKey?: never }
    | ({ companionKind: string } & StatisticCompanionTexts)
  /**
   * Shows the count under the hero `kind` of `module` while both modules are active, worded by
   * this statistic; the hero then links to this statistic's `to`.
   */
  companionOf?: { module: string; kind: string } & StatisticCompanionTexts
}

export interface MapLegendSpec {
  headingKey: I18nKey
  coloring: MapColoring
}

export interface ModuleMap {
  permissions: PermissionRequirement
  /** Sidebar section of the map link; the first active module with a map decides. Defaults to `assets`. */
  navSection?: NavSectionKey
  searchSchema: z.ZodObject
  interactiveLayerIds: readonly string[]
  prefetch?: (queryClient: QueryClient) => void
  /** Listed in the one legend the core map renders for all active modules. */
  legend?: MapLegendSpec
  Overview: ComponentType
  Toolbar?: ComponentType
  Overlay?: ComponentType
  /** Layer of the start page's map preview. */
  PreviewLayer?: ComponentType
}

export interface OutcomeInputProps {
  plan: PlanInListResponse
  /** Outcomes of the stops the input can show; the core completes the rest. */
  onChange: (outcomes: StopOutcomeDto[], valid: boolean) => void
}

/** Where the plan form stands, so a picker that leaves the page can bring the user back. */
export interface PlanFormContext {
  type: 'create' | 'update'
  planId: string | undefined
  transporterId: string | undefined
  trailerId: string | undefined
  saveDraft: () => void
}

export interface StopPickerProps {
  /**
   * Every stop of the plan, including ones the picker cannot resolve. A picker
   * that shows fewer reports through `keepUnresolvedStops`, so those survive.
   */
  value: string[]
  onChange: (stops: string[]) => void
  organizationId: string | undefined
  error: string | undefined
  form: PlanFormContext
}

/** Plan page texts a module words for its own stops; a missing one keeps the core text. */
export interface ModulePlanTexts {
  listDescription?: I18nKey
  listDescriptionCanModify?: I18nKey
  createDescription?: I18nKey
  updateDescription?: I18nKey
  statusUpdateDescription?: I18nKey
  routeErrorAlert?: I18nKey
  routePreviewAriaLabel?: I18nKey
}

export interface ModulePlanning {
  planResource: Resource
  /** Names every plan on the system info page while it is the only active planning module. */
  plansLabelKey?: I18nKey
  texts?: ModulePlanTexts
  /** Must be one of the module's own `capacities`. */
  capacityKind: string
  labelKey: I18nKey
  stopsLabelKey: I18nKey
  stopCountLabelKey: I18nKey
  stopCountKey: I18nKey
  stopIcon: ComponentType<{ className?: string }>
  invalidateOnStatusChange: readonly QueryKey[]
  /** Pages the `StopPicker` may send the user to; the dirty plan form lets them go there. */
  stopPickerPaths: readonly string[]
  /** Warms the board's module parts while its loader runs. */
  prefetch?: (queryClient: QueryClient) => void
  SuggestionsColumn: ComponentType
  StopList: ComponentType<{ plan: PlanResponse }>
  /** Renders `<li>` items into the status card grid of the plan's general tab. */
  PlanSummary: ComponentType<{ plan: PlanResponse }>
  StopPicker: ComponentType<StopPickerProps>
  RouteOverlay: ComponentType<{ plan: PlanResponse }>
  OutcomeInput: ComponentType<OutcomeInputProps>
}

export interface SelectedTarget {
  target: TargetRefDto
  label: string
  detail?: string
}

export interface TargetPickerProps {
  current: TargetRefDto | undefined
  onSelect: (selected: SelectedTarget) => void
}

/** The wizard freezes the position at the scan, so a picker can suggest targets near it. */
export interface TargetWizardStepProps extends TargetPickerProps {
  position: GeolocationFix | null
  geolocationStatus: GeolocationStatus
  geolocationError: string | null
  onRelocate: () => void
}

export type TargetAssignMode = 'activate' | 'reassign'

/** The dialog only picks; the core sends the request and reports back through `pending` and `error`. */
export interface TargetAssignDialogProps {
  open: boolean
  onOpenChange: (open: boolean) => void
  mode: TargetAssignMode
  sensor: SensorResponse
  pending: boolean
  error: string | null
  onConfirm: (selected: SelectedTarget) => void
}

/** What a module's picker gets from the shared assign dialog frame. */
export interface TargetPickerDialogProps {
  mode: TargetAssignMode
  sensor: SensorResponse
  selectedId: string | null
  onSelect: (selected: SelectedTarget) => void
}

/** Sensor texts a module words for its target kind; a missing one keeps the neutral core text. */
export interface ModuleTargetTexts {
  activateAction?: I18nKey
  reassignAction?: I18nKey
  removeLinkAction?: I18nKey
  removeConfirmTitle?: I18nKey
  /** Receives `{status}`, the state the sensor falls back to. */
  removeConfirmDescription?: I18nKey
  activateSuccess?: I18nKey
  reassignSuccess?: I18nKey
  activateConflict?: I18nKey
  reassignNotFound?: I18nKey
  reassignConflict?: I18nKey
  reassignFailed?: I18nKey
  scanDescription?: I18nKey
  alreadyLinkedDescription?: I18nKey
  listSearchPlaceholder?: I18nKey
}

export interface ModuleTarget {
  kind: string
  labelKey: I18nKey
  texts?: ModuleTargetTexts
  /** Key prefixes a link change touches besides the sensor's own. */
  invalidate: readonly QueryKey[]
  AssignDialog: ComponentType<TargetAssignDialogProps>
  WizardStep: ComponentType<TargetWizardStepProps>
  /**
   * `children` is the core's coordinates panel; it belongs between the map and the rows.
   * The core renders no contributed sensor lines (`ContributedSensorLines`) when a
   * placement exists, so the placement must render them itself.
   */
  Placement: ComponentType<{ sensor: SensorResponse; children?: ReactNode }>
  listFilter?: ModuleSensorListFilter
}

export interface FilterControlProps {
  value: string[]
  onChange: (value: string[]) => void
}

export type SensorListFilterProps = FilterControlProps

export interface ModuleSensorListFilter {
  /** Search param of the sensor list; shared links carry it, so it must stay stable. */
  param: string
  Control: ComponentType<SensorListFilterProps>
  /** Renders a `FilterChip` per selected value into the list's active-filter row. */
  Chips: ComponentType<SensorListFilterProps>
  /** The sensors the selection narrows the list to; a query so the route loader can prefetch it. */
  sensorIds: (value: string[]) => UseQueryOptions<string[], Error, string[], QueryKey>
}

export interface ModuleSettingsDraft {
  loading: boolean
  /** The page reports it like a failed load of the core settings. */
  loadError: unknown
  /** Only something valid to send counts; an invalid edit shows through `valid`. */
  dirty: boolean
  valid: boolean
  reset: () => void
  /** Rejects on failure; the page reports one outcome for everything it saved. */
  save: () => Promise<void>
}

export interface ModuleSettingsSectionProps<D extends ModuleSettingsDraft = ModuleSettingsDraft> {
  draft: D
  /** Nothing to edit: the viewer lacks `setting:update`. */
  locked: boolean
}

/** Build it with `defineSettingsSection`, which ties `Section` to the draft `useDraft` returns. */
export interface ModuleSettingsSection<D extends ModuleSettingsDraft = ModuleSettingsDraft> {
  /**
   * Called on every render of the organization page, also where the module is
   * off (`enabled: false`), so it must not fetch then.
   */
  useDraft: (organizationId: string, options: { enabled: boolean }) => D
  Section: ComponentType<ModuleSettingsSectionProps<D>>
}

export interface ModuleRoleTemplate {
  /** The backend's `template_key` of a role template the module ships. */
  key: string
  nameKey: I18nKey
  icon: ComponentType<{ className?: string }>
}

/** How a capacity kind is named wherever the core shows it. */
export interface ModuleCapacityTexts {
  /** Station badge and screen reader prefix, e.g. "Wasser". */
  label: I18nKey
  /** The vehicle's field and sort entry, e.g. "Wassertank". */
  vehicleField: I18nKey
  unit: I18nKey
  /** What a station offers for the kind, e.g. "Wasser auffüllen". */
  stationAction: I18nKey
  demand: I18nKey
  transporter: I18nKey
  transporterUnused: I18nKey
  transporterUsedFormLabel: I18nKey
  transporterUsedHint: I18nKey
}

export interface ModuleCapacityKind {
  kind: string
  icon: ComponentType<{ className?: string }>
  /** Range check of one amount; the core only checks that it is a number. */
  validate: (amount: number) => ValidationIssue | null
  texts: ModuleCapacityTexts
}

/** A measured quantity of a sensor model, as the sensor page names and draws it. */
export interface SensorAbility {
  /** The backend's ability name, e.g. `temperature`. */
  ability: string
  labelKey: I18nKey
  icon: ComponentType<{ className?: string }>
  /** Device health rather than a reading; the measurement profile leaves it out. */
  deviceHealth?: boolean
  /**
   * Colour of the curve a chart draws for one depth of this ability; the
   * measurement profile paints that depth the same. `index` ranks the depth
   * among the model's depths of this ability, shallowest first.
   */
  depthColor?: (depthCm: number, index: number) => string
}

/** A router link as data: the start page renders it, the module only names the target. */
export interface DashboardLink {
  to: string
  params?: Record<string, string>
  search?: Record<string, unknown>
}

export interface DashboardFigureSlot {
  labelKey: I18nKey
  link: DashboardLink
}

export interface AttentionSlot {
  icon: ComponentType<{ className?: string }>
  /** Replaces the row's label as the title; receives `{label}`. */
  titleKey?: I18nKey
  kindLabelKey: I18nKey
  /** The module's own state word, one key or one per severity; the neutral severity word shows without it. */
  stateKey?: I18nKey | Readonly<Record<SeverityResponse, I18nKey>>
  /** Interpolates the row's `reasonValues`, or what `reasonOptions` makes of them. */
  reasonKey: I18nKey
  /** Turns `reasonValues` into the options of `reasonKey`, e.g. a plural `count` or a `context`. */
  reasonOptions?: (values: Readonly<Record<string, number>>) => Record<string, string | number>
  link: (targetId: string) => DashboardLink
}

export interface ModuleDashboard {
  figures?: Readonly<Record<string, DashboardFigureSlot>>
  /** Keyed by the reason code of the row. */
  attention?: Readonly<Record<string, AttentionSlot>>
  setupStep?: {
    titleKey: I18nKey
    textKey: I18nKey
    actionKey: I18nKey
    link: DashboardLink
    totalKind: string
    /** Right needed to create the module's objects; the step shows without link where it is missing. */
    permission: string
    /** The module's place in the setup town; without it the step has no place there. */
    town?: ModuleTown
  }
}

export interface ModuleTown {
  /** Name and explanation of the place for its marker and card. */
  placeKey: I18nKey
  placeTextKey: I18nKey
  /** Announces the module when it newly joins the town. */
  announceKey: I18nKey
  /** Success message once the step is done. */
  doneKey: I18nKey
  /** The kind of place the module's objects need; `kerb` without one. */
  place?: TownPlaceKind
  /** Kept behind a dynamic import so three stays out of the start bundle. */
  load: () => Promise<TownModuleParts>
}

export interface ModuleObjectKind {
  kind: string
  labelKey: I18nKey
  icon: ComponentType<{ className?: string }>
}

export interface ContributedFilterOption {
  value: string
  labelKey: I18nKey
}

export interface ContributedFilterControlProps extends FilterControlProps {
  label: string
}

/** A dropdown of static options, or, for options the task loads itself, its own control. */
type ContributedFilterChoice =
  | {
      mode?: 'multi' | 'single'
      options: ContributedFilterOption[]
      Control?: never
      Chips?: never
    }
  | {
      /** Same contract as the `Control` of a `ModuleSensorListFilter`, plus the translated `labelKey`. */
      Control: ComponentType<ContributedFilterControlProps>
      /** Renders a `FilterChip` per selected value into the list's active-filter row. */
      Chips: ComponentType<FilterControlProps>
      mode?: never
      options?: never
    }

/** Sent as `<task>.<name>` to the inventory's list endpoint; the backend owns the semantics. */
export type ContributedFilter = { name: string; labelKey: I18nKey } & ContributedFilterChoice

/** Sent as `sort=<task>.<name>` beside the inventory's own sorts, with the list's `order`. */
export interface ContributedSort {
  name: string
  labelKey: I18nKey
}

export interface ObjectColoring<S = unknown> {
  labelKey: I18nKey
  coloring: MapColoring
  /** The value of `coloring.property` for an object's state; also for an object without one. */
  toValue: (state?: S) => string
}

export interface ContributedMapLayerProps {
  bbox?: string
  ids?: string[]
  beforeId?: string
}

/** What a task adds to one object kind of the inventory it builds on. */
export interface ObjectContribution<S = unknown> {
  kind: string
  /**
   * Keyed by object id; an object missing from the answer has no state, and so does one whose
   * request is pending or failed. At most 1000 ids per request (the backend's `ObjectIdsBody::MAX`).
   */
  statesByIds: (ids: string[]) => UseQueryOptions<Record<string, S>>
  /** `bbox` is `swLat,swLng,neLat,neLng`. */
  statesInBbox?: (bbox: string) => UseQueryOptions<Record<string, S>>
  /** `loading` while the states request is pending; `state` is undefined then and after a failure. */
  Badge?: ComponentType<{ state?: S; loading?: boolean }>
  DetailSection?: ComponentType<{ id: string; state?: S; loading?: boolean }>
  PickerLine?: ComponentType<{ state?: S; loading?: boolean }>
  /** Renders inside the list card's link, so it must hold no interactive content. */
  ListLine?: ComponentType<{ state?: S; loading?: boolean }>
  /** Renders inside the sensor card's link, so it must hold no interactive content. */
  SensorLine?: ComponentType<{ state?: S; loading?: boolean }>
  filters?: ContributedFilter[]
  sorts?: ContributedSort[]
  /**
   * Names of `filters` the task's own map UI writes into the map search as `<task>.<name>`;
   * the inventory forwards them to its markers request.
   */
  mapFilters?: string[]
  /**
   * Drawn under the inventory's object layers on its maps: add every layer before `beforeId`,
   * the inventory's lowest layer, which is on the map when the component mounts (the inventory
   * mounts `ContributedMapLayers`, which waits for it). `bbox` (`swLat,swLng,neLat,neLng`) and
   * `ids` (the objects the map shows) are passed where the map knows them.
   */
  MapLayer?: ComponentType<ContributedMapLayerProps>
  coloring?: ObjectColoring<S>
  /**
   * Key prefixes of the task's data that follow the objects, e.g. groups placed by their members;
   * the inventory invalidates them after it created, changed, moved or deleted one.
   */
  invalidates?: readonly QueryKey[]
  sensorListFilter?: ModuleSensorListFilter
  /** Vehicle and work the task draws in the setup town for the inventory's objects; the inventory's own win. */
  town?: () => Promise<Pick<TownModuleParts, 'Truck' | 'Work'>>
}

export type ModuleKindDeclaration = { type: 'inventory' } | { type: 'task'; buildsOn?: string }

export interface ModuleManifest {
  key: string
  kind: ModuleKindDeclaration
  /** Sorts the modules wherever their order shows: error lookup, dashboard texts, chart colors. Ties fall back to the key. */
  order: number
  labelKey: I18nKey
  /** Symbol of the module's card on the areas page. */
  icon: ComponentType<{ className?: string }>
  /** One line under the module's name saying what it covers. */
  descriptionKey: I18nKey
  i18n: ModuleI18n
  nav?: ModuleNav
  routePermissions?: Readonly<Record<string, PermissionRequirement>>
  resources?: readonly ModuleResource[]
  /** Names and icons of the role templates the module ships; the stored name shows without one. */
  roleTemplates?: readonly ModuleRoleTemplate[]
  /** What the module contributes to the start page: figure and attention slots, and its setup step. */
  dashboard?: ModuleDashboard
  statistics?: Readonly<Record<string, ModuleStatistic>>
  map?: ModuleMap
  planning?: ModulePlanning
  /** Capacity kinds the module declares in the backend, as vehicles and stations show them. */
  capacities?: readonly ModuleCapacityKind[]
  /** Abilities of the module's sensor models; the core describes only device abilities itself. */
  abilities?: readonly SensorAbility[]
  targets?: readonly ModuleTarget[]
  /** Object kinds an inventory module offers to the tasks building on it. */
  objects?: readonly ModuleObjectKind[]
  /** What a task adds to the object kinds of its inventory. */
  objectContributions?: readonly ObjectContribution[]
  settingsSection?: ModuleSettingsSection
  /** Rendered on every sensor's detail page; the module decides itself whether it has something to show. */
  sensorInsights?: ComponentType<{ sensor: SensorResponse }>
}
