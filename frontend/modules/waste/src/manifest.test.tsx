import { describe, expect, it, vi } from 'vitest'
import { getI18n } from '@green-ecolution/module-kit/lib/i18n/instance'
import type { I18nKey } from '@green-ecolution/module-kit/modules/types'
import { wasteManifest } from './manifest'

// Node loads fiber's CommonJS build here, whose `require("three")` prints a deprecation warning.
vi.mock('@react-three/fiber', () => ({ useFrame: () => undefined }))

describe('waste capacity kind', () => {
  it('names the cargo volume wherever the core shows a capacity', () => {
    const t = getI18n().t
    const [cargo] = wasteManifest.capacities ?? []
    expect(cargo.kind).toBe('cargo_volume')
    expect(t(wasteManifest.labelKey)).toBe('Abfall')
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

describe('waste navigation', () => {
  it('lists the waste bins under the assets, guarded by waste_bin:read', () => {
    const t = getI18n().t
    expect(
      wasteManifest.nav?.links.map(({ to, section, labelKey }) => [to, section, t(labelKey)]),
    ).toEqual([['/waste-bins', 'assets', 'Abfallbehälter']])
    expect(wasteManifest.routePermissions?.['/waste-bins']).toEqual(['waste_bin:read'])
  })

  it('leaves the section of the map link to the core default', () => {
    expect(wasteManifest.map).toBeDefined()
    expect(wasteManifest.map?.navSection).toBeUndefined()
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
    dashboard.setupStep!.titleKey,
    dashboard.setupStep!.textKey,
    dashboard.setupStep!.actionKey,
    dashboard.setupStep!.town!.placeKey,
    dashboard.setupStep!.town!.placeTextKey,
    dashboard.setupStep!.town!.announceKey,
    dashboard.setupStep!.town!.doneKey,
  ].filter((key): key is I18nKey => !!key)

  it('contributes the figure and the attention reason the backend sends', () => {
    expect(Object.keys(dashboard.figures ?? {})).toEqual(['bin_full'])
    expect(Object.keys(dashboard.attention ?? {})).toEqual(['bin_full'])
    expect(dashboard.setupStep?.totalKind).toBe('bin')
  })

  it.each(slotKeys)('has a German and an English text for %s', (key) => {
    expect(lookup(deCatalog, key)).toEqual(expect.any(String))
    expect(lookup(enCatalog, key)).toEqual(expect.any(String))
  })

  it('links to the full bins and to the bin', () => {
    expect(dashboard.figures?.bin_full.link).toEqual({
      to: '/waste-bins',
      search: { page: 1, fillState: 'full' },
    })
    expect(dashboard.attention?.bin_full.link('b-1')).toEqual({
      to: '/waste-bins/$wasteBinId',
      params: { wasteBinId: 'b-1' },
    })
    expect(dashboard.setupStep?.link).toEqual({ to: '/waste-bins/new' })
  })

  it('words the attention row after the bin', () => {
    const t = getI18n().t
    const slot = dashboard.attention!.bin_full
    expect(t(slot.titleKey!, { label: 'B-0042' })).toBe('Behälter B-0042')
    expect(t(slot.reasonKey, { percent: 92 })).toBe('92 % voll')
    expect(t(slot.stateKey as I18nKey)).toBe('Voll')
  })

  it('words its place in the setup town', () => {
    const t = getI18n().t
    const town = dashboard.setupStep!.town!
    expect(t(town.placeKey)).toBe('Abfallbehälter')
    expect(t(town.placeTextKey)).toBe(
      'Hier stehen deine Behälter. Der Sammelwagen leert sie auf seiner Tour.',
    )
    expect(t(town.announceKey)).toBe(
      'Erfasse Behälter, dann stehen sie hier in der Stadt und der Sammelwagen leert sie.',
    )
    expect(t(town.doneKey)).toBe('Die ersten Behälter stehen.')
  })

  it('brings its bins, the refuse truck and the emptying to the setup town', async () => {
    const parts = await dashboard.setupStep!.town!.load()
    expect(parts.Objects).toBeTypeOf('function')
    expect(parts.Truck).toBeTypeOf('function')
    expect(parts.Work).toBeTypeOf('function')
  })

  it('draws a lazy preview layer on the map', () => {
    expect(wasteManifest.map?.PreviewLayer).toMatchObject({ $$typeof: Symbol.for('react.lazy') })
  })
})
