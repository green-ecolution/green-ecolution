import { describe, expect, it, vi } from 'vitest'
import Tree from '@green-ecolution/module-kit/components/icons/Tree'
import { getI18n } from '@green-ecolution/module-kit/lib/i18n/instance'
import type { I18nKey } from '@green-ecolution/module-kit/modules/types'
import { treesManifest } from './manifest'

// Node loads fiber's CommonJS build here, whose `require("three")` prints a deprecation warning.
vi.mock('@react-three/fiber', () => ({ useFrame: () => undefined }))

describe('trees module', () => {
  it('is an inventory that offers the tree kind to tasks', () => {
    const t = getI18n().t
    expect(treesManifest.key).toBe('trees')
    expect(treesManifest.kind).toEqual({ type: 'inventory' })
    expect(treesManifest.order).toBe(5)
    expect(t(treesManifest.labelKey)).toBe('Bäume')
    expect(treesManifest.objects).toEqual([
      { kind: 'tree', labelKey: 'trees:entity.tree', icon: Tree },
    ])
    expect(t('trees:entity.tree')).toBe('Baum')
  })

  it('keeps the resource of the trees, so stored roles stay valid', () => {
    expect(treesManifest.resources?.map(({ key }) => key)).toEqual(['tree'])
  })

  it('registers the trees namespace only', () => {
    expect(treesManifest.i18n.namespaces).toEqual(['trees'])
  })
})

describe('trees navigation', () => {
  it('lists the trees among the green spaces, guarded by tree:read', () => {
    const t = getI18n().t
    expect(
      treesManifest.nav?.links.map(({ to, section, labelKey }) => [to, section, t(labelKey)]),
    ).toEqual([['/trees', 'greenspaces', 'Bäume']])
    expect(treesManifest.routePermissions?.['/trees']).toEqual(['tree:read'])
  })

  it('puts the map link among the green spaces and opens it with tree:read', () => {
    expect(treesManifest.map?.navSection).toBe('greenspaces')
    expect(treesManifest.map?.permissions).toEqual(['tree:read'])
  })

  it('draws no static legend, a task’s coloring brings its own', () => {
    expect(treesManifest.map?.legend).toBeUndefined()
  })

  it('opens a tree by a click on its point', () => {
    expect(treesManifest.map?.interactiveLayerIds).toEqual(['gec-tree-points'])
  })

  it('keeps links to a tree on the map valid', () => {
    expect(treesManifest.map?.searchSchema.parse({ tree: 't-1' })).toEqual({ tree: 't-1' })
  })
})

const lookup = (catalog: object, key: I18nKey): unknown =>
  key
    .replace(':', '.')
    .split('.')
    .reduce<unknown>((node, part) => (node as Record<string, unknown> | undefined)?.[part], catalog)

const deCatalog = (await import('./locales/de')).default
const enCatalog = (await import('./locales/en')).default

describe('trees dashboard contribution', () => {
  const setup = treesManifest.dashboard!.setupStep!
  const keys = [
    setup.titleKey,
    setup.textKey,
    setup.actionKey,
    setup.town!.placeKey,
    setup.town!.placeTextKey,
    setup.town!.announceKey,
    setup.town!.doneKey,
    treesManifest.labelKey,
    treesManifest.descriptionKey,
    treesManifest.statistics!.tree.labelKey,
    treesManifest.statistics!.tree.chartLabelKey!,
  ]

  it('counts trees and sends the user to the placement on the map', () => {
    expect(setup.totalKind).toBe('tree')
    expect(setup.permission).toBe('tree:create')
    expect(setup.link).toEqual({ to: '/map/trees/new' })
  })

  it.each(keys)('has a German and an English text for %s', (key) => {
    expect(lookup(deCatalog, key)).toEqual(expect.any(String))
    expect(lookup(enCatalog, key)).toEqual(expect.any(String))
  })

  it('brings its trees to the setup town and no vehicle', async () => {
    const parts = await setup.town!.load()
    expect(parts.Objects).toBeTypeOf('function')
    expect(parts.Truck).toBeUndefined()
    expect(parts.Work).toBeUndefined()
  })
})

describe('trees statistics', () => {
  it('features the tree count and links it to the tree list', () => {
    const t = getI18n().t
    const { tree } = treesManifest.statistics ?? {}
    expect(t(tree.labelKey)).toBe('Bäume gesamt')
    expect(tree.to).toBe('/trees')
    expect(tree.hero).toEqual({})
  })
})

describe('trees catalogs', () => {
  it('names the tree detail page after its number', () => {
    expect(getI18n().t('trees:detail.title', { number: 1234 })).toBe('Baum: 1234')
  })

  it('words the code of a tree that is not yet planted', () => {
    expect(lookup(deCatalog, 'trees:errors.code.trees.tree.not_yet_planted')).toEqual(
      expect.any(String),
    )
    expect(lookup(enCatalog, 'trees:errors.code.trees.tree.not_yet_planted')).toEqual(
      expect.any(String),
    )
  })
})
