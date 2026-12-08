import { describe, expect, it } from 'vitest'
import { getI18n } from '@green-ecolution/module-kit/lib/i18n/instance'
import type { I18nKey } from '@green-ecolution/module-kit/modules/types'
import { BINS, BIN_KIND } from '@green-ecolution/module-bins/public'
import { wasteManifest } from './manifest'

describe('waste capacity kind', () => {
  it('names the cargo volume wherever the core shows a capacity', () => {
    const t = getI18n().t
    const [cargo] = wasteManifest.capacities ?? []
    expect(cargo.kind).toBe('cargo_volume')
    expect(t(wasteManifest.labelKey)).toBe('Entleerung')
    expect(t(cargo.texts.label)).toBe('Laderaum')
    expect(t(cargo.texts.vehicleField)).toBe('Laderaum')
    expect(t(cargo.texts.unit)).toBe('Liter')
    expect(t(cargo.texts.stationAction)).toBe('Laderaum entladen')
    expect(t(cargo.texts.demand)).toBe('Benötigtes Ladevolumen')
    expect(t(cargo.texts.transporter)).toBe('Laderaum des Fahrzeugs')
    expect(t(cargo.texts.transporterUnused)).toBe('Bleibt leer, nur der Anhänger lädt')
    expect(t(cargo.texts.transporterUsedFormLabel)).toBe('Laderaum des Fahrzeugs mitnutzen')
    expect(t(cargo.texts.transporterUsedHint)).toMatch(
      /^Abwählen, wenn nur der Anhänger geladen wird/,
    )
  })
})

describe('waste planning', () => {
  it('plans the cargo volume of its own capacity kind', () => {
    expect(wasteManifest.planning?.capacityKind).toBe('cargo_volume')
  })
})

describe('waste as a task on bins', () => {
  const [contribution] = wasteManifest.objectContributions ?? []

  it('builds on the bins inventory', () => {
    expect(wasteManifest.kind).toEqual({ type: 'task', buildsOn: BINS })
    expect(contribution.kind).toBe(BIN_KIND)
  })

  it('contributes the fill state to the bin kind', () => {
    expect(wasteManifest.objectContributions).toHaveLength(1)
    expect(contribution.filters?.map(({ name }) => name)).toEqual(['fill_state'])
    expect(contribution.filters?.[0].options!.map(({ value }) => value)).toEqual([
      'full',
      'normal',
      'empty',
      'unknown',
    ])
    expect(contribution.Badge).toBeDefined()
    expect(contribution.DetailSection).toBeDefined()
    expect(contribution.PickerLine).toBeDefined()
    expect(contribution.SensorLine).toBeDefined()
    expect(contribution.statesInBbox).toBeDefined()
  })

  it('colors the map by fill state and leaves a bin without a state to the neutral fallback', () => {
    expect(contribution.coloring?.toValue({ fillState: 'full' })).toBe('full')
    expect(contribution.coloring?.toValue(undefined)).toBe('none')
  })

  it('draws its truck and work in the town of the bins', async () => {
    const parts = await contribution.town?.()
    expect(Object.keys(parts ?? {}).sort()).toEqual(['Truck', 'Work'])
  })
})

describe('waste module', () => {
  it('declares only the collection plan resource, the bins are the inventory’s', () => {
    expect(wasteManifest.resources?.map(({ key }) => key)).toEqual(['collection_plan'])
  })

  it('has no navigation, map, targets or setup step of its own', () => {
    expect(wasteManifest.nav).toBeUndefined()
    expect(wasteManifest.map).toBeUndefined()
    expect(wasteManifest.targets).toBeUndefined()
    expect(wasteManifest.dashboard?.setupStep).toBeUndefined()
  })

  it('offers the full threshold as the module’s settings section', () => {
    expect(wasteManifest.settingsSection).toBeDefined()
  })
})

const lookup = (catalog: object, key: I18nKey): unknown =>
  key
    .replace(':', '.')
    .split('.')
    .reduce<unknown>((node, part) => (node as Record<string, unknown> | undefined)?.[part], catalog)

const deCatalog = (await import('./locales/de')).default
const enCatalog = (await import('./locales/en')).default

describe('waste dashboard contribution', () => {
  const dashboard = wasteManifest.dashboard!
  const slotKeys = [
    ...Object.values(dashboard.figures ?? {}).map((slot) => slot.labelKey),
    ...Object.values(dashboard.attention ?? {}).flatMap((slot) => [
      slot.titleKey,
      slot.kindLabelKey,
      slot.reasonKey,
      slot.stateKey as I18nKey,
    ]),
  ].filter((key): key is I18nKey => !!key)

  it('contributes the figure and the attention reason the backend sends', () => {
    expect(Object.keys(dashboard.figures ?? {})).toEqual(['bin_full'])
    expect(Object.keys(dashboard.attention ?? {})).toEqual(['bin_full'])
  })

  it.each(slotKeys)('has a German and an English text for %s', (key) => {
    expect(lookup(deCatalog, key)).toEqual(expect.any(String))
    expect(lookup(enCatalog, key)).toEqual(expect.any(String))
  })

  it('the_figure_links_to_the_filtered_bin_list', () => {
    expect(dashboard.figures?.bin_full.link).toEqual({
      to: '/bins',
      search: { page: 1, 'waste.fill_state': ['full'] },
    })
  })

  it('links the attention row to the bin', () => {
    expect(dashboard.attention?.bin_full.link('b-1')).toEqual({
      to: '/bins/$binId',
      params: { binId: 'b-1' },
    })
  })

  it('words the attention row after the bin', () => {
    const t = getI18n().t
    const slot = dashboard.attention!.bin_full
    expect(t(slot.titleKey!, { label: 'B-0042' })).toBe('Behälter B-0042')
    expect(t(slot.reasonKey, { percent: 92 })).toBe('92 % voll')
    expect(t(slot.stateKey as I18nKey)).toBe('Voll')
  })
})
