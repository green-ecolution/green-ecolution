import { Trash2 } from 'lucide-react'
import { describe, expect, it, vi } from 'vitest'
import { getI18n } from '@green-ecolution/module-kit/lib/i18n/instance'
import type { I18nKey } from '@green-ecolution/module-kit/modules/types'
import { binsManifest } from './manifest'

// Node loads fiber's CommonJS build here, whose `require("three")` prints a deprecation warning.
vi.mock('@react-three/fiber', () => ({ useFrame: () => undefined }))

describe('bins module', () => {
  it('is an inventory that offers the bin kind to tasks', () => {
    const t = getI18n().t
    expect(binsManifest.key).toBe('bins')
    expect(binsManifest.kind).toEqual({ type: 'inventory' })
    expect(binsManifest.order).toBe(15)
    expect(t(binsManifest.labelKey)).toBe('Abfallbehälter')
    expect(binsManifest.objects).toEqual([
      { kind: 'bin', labelKey: 'bins:entity.bin', icon: Trash2 },
    ])
    expect(t('bins:entity.bin')).toBe('Abfallbehälter')
  })

  it('keeps the resource of the bins, so stored roles stay valid', () => {
    expect(binsManifest.resources?.map(({ key }) => key)).toEqual(['waste_bin'])
  })
})

describe('bins navigation', () => {
  it('lists the bins under the assets, guarded by waste_bin:read', () => {
    const t = getI18n().t
    expect(
      binsManifest.nav?.links.map(({ to, section, labelKey }) => [to, section, t(labelKey)]),
    ).toEqual([['/bins', 'assets', 'Abfallbehälter']])
    expect(binsManifest.routePermissions?.['/bins']).toEqual(['waste_bin:read'])
  })

  it('leaves the section of the map link to the core default', () => {
    expect(binsManifest.map).toBeDefined()
    expect(binsManifest.map?.navSection).toBeUndefined()
  })

  it('draws no static legend, a task’s coloring brings its own', () => {
    expect(binsManifest.map?.legend).toBeUndefined()
  })

  it('draws a lazy preview layer and a toolbar on the map', () => {
    expect(binsManifest.map?.PreviewLayer).toMatchObject({ $$typeof: Symbol.for('react.lazy') })
    expect(binsManifest.map?.Toolbar).toMatchObject({ $$typeof: Symbol.for('react.lazy') })
  })
})

const lookup = (catalog: object, key: I18nKey): unknown =>
  key
    .replace(':', '.')
    .split('.')
    .reduce<unknown>((node, part) => (node as Record<string, unknown> | undefined)?.[part], catalog)

const deCatalog = (await import('./locales/de')).default
const enCatalog = (await import('./locales/en')).default

describe('bins dashboard contribution', () => {
  const setup = binsManifest.dashboard!.setupStep!
  const keys = [
    setup.titleKey,
    setup.textKey,
    setup.actionKey,
    setup.town!.placeKey,
    setup.town!.placeTextKey,
    setup.town!.announceKey,
    setup.town!.doneKey,
    binsManifest.labelKey,
    binsManifest.descriptionKey,
    binsManifest.statistics!.bin.labelKey,
  ]

  it('counts bins and sends the user to the create form', () => {
    expect(setup.totalKind).toBe('bin')
    expect(setup.permission).toBe('waste_bin:create')
    expect(setup.link).toEqual({ to: '/bins/new' })
    expect(binsManifest.statistics?.bin.to).toBe('/bins')
  })

  it.each(keys)('has a German and an English text for %s', (key) => {
    expect(lookup(deCatalog, key)).toEqual(expect.any(String))
    expect(lookup(enCatalog, key)).toEqual(expect.any(String))
  })

  it('words its place in the setup town', () => {
    const t = getI18n().t
    const town = setup.town!
    expect(t(town.placeKey)).toBe('Abfallbehälter')
    expect(t(town.doneKey)).toBe('Die ersten Behälter stehen.')
  })

  it('brings its bins to the setup town and no vehicle', async () => {
    const parts = await setup.town!.load()
    expect(parts.Objects).toBeTypeOf('function')
    expect(parts.Truck).toBeUndefined()
    expect(parts.Work).toBeUndefined()
  })
})
