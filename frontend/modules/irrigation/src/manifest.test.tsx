import { describe, expect, it } from 'vitest'
import { getI18n } from '@green-ecolution/module-kit/lib/i18n/instance'
import { cardDescriptionKeys, coreCardsShown } from '@green-ecolution/module-kit/modules/dashboard'
import { interactiveLayerIdsFor, mapSearchSchemaFor } from '@green-ecolution/module-kit/modules/map'
import { irrigationManifest } from './manifest'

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

describe('irrigation dashboard cards', () => {
  it('takes the irrigation wording while irrigation is active', () => {
    expect(cardDescriptionKeys([irrigationManifest])).toEqual({
      map: 'irrigation:dashboard.mapCardDescription',
      plans: 'irrigation:dashboard.plansCardDescription',
    })
  })

  it('shows both the map and the plan card while irrigation is active', () => {
    expect(coreCardsShown([irrigationManifest])).toEqual({ map: true, plans: true })
  })
})

describe('irrigation statistics', () => {
  it('words the counts the system info page shows', () => {
    const t = getI18n().t
    const { tree, cluster } = irrigationManifest.statistics ?? {}
    expect(t(tree.labelKey)).toBe('Bäume gesamt')
    expect(t(tree.hero!.companionKey, { count: 30 })).toBe('in 30 Bewässerungsgruppen verwaltet')
    expect(t(tree.hero!.linkLabelKey)).toBe('Alle Bewässerungsgruppen ansehen')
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
