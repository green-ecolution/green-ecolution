import { describe, expect, it } from 'vitest'
import { getI18n } from '@green-ecolution/module-kit/lib/i18n/instance'
import { wasteManifest } from './manifest'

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
