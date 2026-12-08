import { describe, expect, it, vi } from 'vitest'
import { getI18n } from '@green-ecolution/module-kit/lib/i18n/instance'
import type { I18nKey } from '@green-ecolution/module-kit/modules/types'
import { interactiveLayerIdsFor, mapSearchSchemaFor } from '@green-ecolution/module-kit/modules/map'
import { irrigationManifest } from './manifest'

// Node loads fiber's CommonJS build here, whose `require("three")` prints a deprecation warning.
vi.mock('@react-three/fiber', () => ({ useFrame: () => undefined }))

describe('irrigation map', () => {
  it('keeps existing irrigation links with ?cluster= valid', () => {
    const search = mapSearchSchemaFor([irrigationManifest]).parse({
      cluster: 'c-1',
      tree: 't-1',
      wateringStatuses: ['bad'],
      q: 'Nord',
    })
    expect(search).toEqual({ cluster: 'c-1', tree: 't-1', wateringStatuses: ['bad'], q: 'Nord' })
  })

  it('names the irrigation tree, cluster and boundary layers', () => {
    expect(interactiveLayerIdsFor([irrigationManifest])).toEqual([
      'gec-tree-points',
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
    dashboard.setupStep!.titleKey,
    dashboard.setupStep!.textKey,
    dashboard.setupStep!.actionKey,
    dashboard.setupStep!.town!.placeKey,
    dashboard.setupStep!.town!.placeTextKey,
    dashboard.setupStep!.town!.announceKey,
    dashboard.setupStep!.town!.doneKey,
  ].filter((key): key is I18nKey => !!key)

  it('contributes the figures and the attention reason the backend sends', () => {
    expect(Object.keys(dashboard.figures ?? {})).toEqual(['cluster_bad'])
    expect(Object.keys(dashboard.attention ?? {})).toEqual(['cluster_dry'])
    expect(dashboard.setupStep?.totalKind).toBe('tree')
  })

  it.each(slotKeys)('has a German and an English text for %s', (key) => {
    expect(lookup(deCatalog, key)).toEqual(expect.any(String))
    expect(lookup(enCatalog, key)).toEqual(expect.any(String))
  })

  it('links to filtered lists and to the group', () => {
    expect(dashboard.figures?.cluster_bad.link).toEqual({
      to: '/treecluster',
      search: { page: 1, wateringStatuses: ['bad'] },
    })
    expect(dashboard.attention?.cluster_dry.link('c-1')).toEqual({
      to: '/treecluster/$treeclusterId',
      params: { treeclusterId: 'c-1' },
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

  it('brings its trees, the watering truck and the watering to the setup town', async () => {
    const parts = await dashboard.setupStep!.town!.load()
    expect(parts.Objects).toBeTypeOf('function')
    expect(parts.Truck).toBeTypeOf('function')
    expect(parts.Work).toBeTypeOf('function')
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
    const { tree, cluster } = irrigationManifest.statistics ?? {}
    expect(t(tree.labelKey)).toBe('Bäume gesamt')
    expect(t(tree.hero!.companionKey!, { count: 30 })).toBe('in 30 Bewässerungsgruppen verwaltet')
    expect(t(tree.hero!.linkLabelKey!)).toBe('Alle Bewässerungsgruppen ansehen')
    expect(tree.to).toBe('/treecluster')
    expect(t(cluster.subtitleKey!)).toBe('Verwaltete Bewässerungsgruppen')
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
      ['/treecluster', 'greenspaces', 'Bewässerungsgruppen'],
      ['/trees', 'greenspaces', 'Bäume'],
      ['/evaluations', 'analysis', 'Auswertung'],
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

  it('names the tree detail page after its number', () => {
    expect(getI18n().t('tree:detail.title', { number: 1234 })).toBe('Baum: 1234')
  })
})
