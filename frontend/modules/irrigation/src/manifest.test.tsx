import { describe, expect, it, vi } from 'vitest'
import { getI18n } from '@green-ecolution/module-kit/lib/i18n/instance'
import type { I18nKey } from '@green-ecolution/module-kit/modules/types'
import {
  interactiveLayerIdsFor,
  mapFilterParams,
  mapSearchSchemaFor,
} from '@green-ecolution/module-kit/modules/map'
import { TREE_KIND, TREES } from '@green-ecolution/module-trees/public'
import { irrigationManifest } from './manifest'
import { irrigationMapSearchSchema } from './lib/mapSearch'
import { clusterQueries } from './api/queries'
import { treeStatesByIds } from './api/states'

// Node loads fiber's CommonJS build here, whose `require("three")` prints a deprecation warning.
vi.mock('@react-three/fiber', () => ({ useFrame: () => undefined }))

describe('irrigation map', () => {
  it('keeps existing irrigation links with ?cluster= valid', () => {
    const search = mapSearchSchemaFor([irrigationManifest]).parse({
      cluster: 'c-1',
      'irrigation.watering_status': ['bad'],
      q: 'Nord',
    })
    expect(search).toEqual({ cluster: 'c-1', 'irrigation.watering_status': ['bad'], q: 'Nord' })
  })

  it('reads the status filter from the key the trees forward to their markers request', () => {
    const [contribution] = irrigationManifest.objectContributions ?? []
    const params = mapFilterParams(irrigationManifest.key, contribution)

    expect(params).toEqual(['irrigation.watering_status'])
    expect(Object.keys(irrigationMapSearchSchema.shape)).toEqual(expect.arrayContaining(params))
  })

  it('leaves the legend to the coloring it contributes to the trees', () => {
    expect(irrigationManifest.map?.legend).toBeUndefined()
  })

  it('names the irrigation cluster and boundary layers', () => {
    expect(interactiveLayerIdsFor([irrigationManifest])).toEqual([
      'gec-cluster-markers',
      'gec-boundary-fill',
    ])
  })
})

const lookup = (catalog: object, key: I18nKey): unknown =>
  key
    .replace(':', '.')
    .split('.')
    .reduce<unknown>((node, part) => (node as Record<string, unknown> | undefined)?.[part], catalog)

const deCatalog = (await import('./locales/de')).default
const enCatalog = (await import('./locales/en')).default

describe('irrigation dashboard contribution', () => {
  const dashboard = irrigationManifest.dashboard!
  const slotKeys = [
    ...Object.values(dashboard.figures ?? {}).map((slot) => slot.labelKey),
    ...Object.values(dashboard.attention ?? {}).flatMap((slot) => [
      slot.kindLabelKey,
      slot.reasonKey,
      ...(typeof slot.stateKey === 'object' ? Object.values(slot.stateKey) : [slot.stateKey]),
    ]),
  ].filter((key): key is I18nKey => !!key)

  it('contributes the figures and the attention reason the backend sends', () => {
    expect(Object.keys(dashboard.figures ?? {})).toEqual(['cluster_bad'])
    expect(Object.keys(dashboard.attention ?? {})).toEqual(['cluster_dry'])
    expect(dashboard.setupStep).toBeUndefined()
  })

  it.each(slotKeys)('has a German and an English text for %s', (key) => {
    expect(lookup(deCatalog, key)).toEqual(expect.any(String))
    expect(lookup(enCatalog, key)).toEqual(expect.any(String))
  })

  it('links to filtered lists and to the group', () => {
    expect(dashboard.figures?.cluster_bad.link).toEqual({
      to: '/irrigation/clusters',
      search: { page: 1, wateringStatuses: ['bad'] },
    })
    expect(dashboard.attention?.cluster_dry.link('c-1')).toEqual({
      to: '/irrigation/clusters/$clusterId',
      params: { clusterId: 'c-1' },
    })
  })

  it('words the attention row with the groups own state', () => {
    const t = getI18n().t
    const slot = dashboard.attention!.cluster_dry
    expect(t(slot.reasonKey, { affected: 3, total: 12 })).toBe('3 von 12 Bäumen')
    expect(slot.titleKey).toBeUndefined()
    expect(slot.stateKey).toBeTypeOf('object')
    const states = slot.stateKey as Record<'critical' | 'warning', I18nKey>
    expect(t(states.critical)).toBe('Sehr trocken')
    expect(t(states.warning)).toBe('Leicht trocken')
  })

  it('draws a lazy preview layer on the map', () => {
    expect(irrigationManifest.map?.PreviewLayer).toMatchObject({
      $$typeof: Symbol.for('react.lazy'),
    })
  })
})

describe('irrigation statistics', () => {
  it('words the counts the system info page shows', () => {
    const t = getI18n().t
    const { cluster } = irrigationManifest.statistics ?? {}
    expect(Object.keys(irrigationManifest.statistics ?? {})).toEqual(['cluster'])
    expect(t(cluster.subtitleKey!)).toBe('Verwaltete Bewässerungsgruppen')
  })

  it('counts its groups under the hero of the trees', () => {
    const t = getI18n().t
    const { companionOf } = irrigationManifest.statistics?.cluster ?? {}
    expect(companionOf).toMatchObject({ module: TREES, kind: TREE_KIND })
    expect(t(companionOf!.companionKey, { count: 4 })).toBe('in 4 Bewässerungsgruppen verwaltet')
    expect(t(companionOf!.linkLabelKey)).toBe('Alle Bewässerungsgruppen ansehen')
  })
})

describe('irrigation as a task on trees', () => {
  const [contribution] = irrigationManifest.objectContributions ?? []

  it('builds on the trees inventory', () => {
    expect(irrigationManifest.kind).toEqual({ type: 'task', buildsOn: TREES })
    expect(irrigationManifest.objectContributions).toHaveLength(1)
    expect(contribution.kind).toBe(TREE_KIND)
  })

  it('says what it adds to the trees', () => {
    const t = getI18n().t
    expect(t(irrigationManifest.descriptionKey)).toBe('Gießstatus, Gruppen und Gießtouren')
  })

  it('contributes watering status and group to the tree kind', () => {
    expect(contribution.filters?.map(({ name }) => name)).toEqual(['watering_status', 'cluster'])
    expect(contribution.filters?.[0].options?.map(({ value }) => value)).toEqual([
      'good',
      'moderate',
      'bad',
      'just_watered',
      'unknown',
    ])
    expect(contribution.filters?.[1].Control).toBeDefined()
    expect(contribution.filters?.[1].Chips).toBeDefined()
    expect(contribution.sorts?.map(({ name }) => name)).toEqual([
      'watering_status',
      'last_watered',
      'cluster',
    ])
    expect(contribution.mapFilters).toEqual(['watering_status'])
    expect(contribution.Badge).toBeDefined()
    expect(contribution.DetailSection).toBeDefined()
    expect(contribution.PickerLine).toBeDefined()
    expect(contribution.SensorLine).toBeDefined()
    expect(contribution.MapLayer).toBeDefined()
    expect(contribution.statesInBbox).toBeDefined()
  })

  it('has texts for its filters and sorts', () => {
    const t = getI18n().t
    expect(contribution.filters?.map(({ labelKey }) => t(labelKey))).toEqual(['Status', 'Gruppe'])
    expect(contribution.sorts?.map(({ labelKey }) => t(labelKey))).toEqual([
      'Bewässerungszustand',
      'Letzte Bewässerung',
      'Bewässerungsgruppe',
    ])
  })

  it('colors the trees by watering status and a tree without state as unknown', () => {
    expect(contribution.coloring?.coloring.property).toBe('status')
    expect(contribution.coloring?.toValue({ wateringStatus: 'bad' })).toBe('bad')
    expect(contribution.coloring?.toValue(undefined)).toBe('unknown')
  })

  it('narrows the sensor list to the sensors of the chosen groups', () => {
    const { sensorListFilter } = contribution
    expect(sensorListFilter?.param).toBe('clusterIds')
    expect(sensorListFilter?.sensorIds(['c2', 'c1']).queryKey).toEqual([
      'sensors',
      'by-cluster',
      ['c1', 'c2'],
    ])
  })

  it('has the trees refresh its groups and tree states after they changed a tree', () => {
    const covered = (key: readonly unknown[]) =>
      (contribution.invalidates ?? []).some((root) =>
        root.every((part, index) => key[index] === part),
      )
    expect(covered(clusterQueries.detail('c1').queryKey)).toBe(true)
    expect(covered(clusterQueries.markers().queryKey)).toBe(true)
    expect(covered(clusterQueries.boundaries().queryKey)).toBe(true)
    expect(covered(treeStatesByIds(['t1']).queryKey)).toBe(true)
  })

  it('draws its tanker and watering in the town of the trees', async () => {
    const parts = await contribution.town?.()
    expect(Object.keys(parts ?? {}).sort()).toEqual(['Truck', 'Work'])
  })
})

describe('irrigation capacity kind', () => {
  it('names water wherever the core shows a capacity', () => {
    const t = getI18n().t
    const [water] = irrigationManifest.capacities ?? []
    expect(water.kind).toBe('water')
    expect(t(irrigationManifest.labelKey)).toBe('Bewässerung')
    expect(t(water.texts.label)).toBe('Wasser')
    expect(t(water.texts.vehicleField)).toBe('Wassertank')
    expect(t(water.texts.unit)).toBe('Liter')
    expect(t(water.texts.stationAction)).toBe('Wasser auffüllen')
    expect(t(water.texts.demand)).toBe('Benötigtes Wasser')
    expect(t(water.texts.transporter)).toBe('Wassertank des Fahrzeugs')
    expect(t(water.texts.transporterUnused)).toBe('Bleibt leer, nur der Anhänger führt Wasser')
    expect(t(water.texts.transporterUsedFormLabel)).toBe('Wassertank des Fahrzeugs mitnutzen')
  })
})

describe('irrigation planning', () => {
  it('plans water and counts its stops as groups', () => {
    const t = getI18n().t
    const planning = irrigationManifest.planning!
    expect(planning.capacityKind).toBe('water')
    expect(t(planning.stopsLabelKey)).toBe('Bewässerungsgruppen')
    expect(t(planning.stopCountLabelKey)).toBe('Anzahl der Bewässerungsgruppen')
    expect(t(planning.stopCountKey, { count: 3 })).toBe('3 Gruppen')
  })
})

describe('irrigation navigation', () => {
  it('keeps its links in their old order and sections', () => {
    const t = getI18n().t
    expect(
      irrigationManifest.nav?.links.map(({ to, section, labelKey }) => [to, section, t(labelKey)]),
    ).toEqual([
      ['/irrigation/clusters', 'greenspaces', 'Bewässerungsgruppen'],
      ['/irrigation/evaluation', 'analysis', 'Auswertung'],
    ])
  })

  it('puts the map link among the green spaces', () => {
    expect(irrigationManifest.map?.navSection).toBe('greenspaces')
  })
})

describe('irrigation catalogs', () => {
  it('registers its namespaces, the irrigation one among them', () => {
    expect(irrigationManifest.i18n.namespaces).toContain('irrigation')
    expect(getI18n().options.ns).toEqual(
      expect.arrayContaining([...irrigationManifest.i18n.namespaces]),
    )
  })
})
