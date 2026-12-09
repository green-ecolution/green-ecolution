import { expect, it } from 'vitest'
import de from '../locales/de/trees.json'
import en from '../locales/en/trees.json'
import { TREES_VALIDATION_KEYS } from './validationKeys'

type Catalog = Record<string, unknown>

function textOf(catalog: Catalog, key: string): unknown {
  return ['validation', ...key.split('.')].reduce<unknown>(
    (node, part) => (node as Catalog | undefined)?.[part],
    catalog,
  )
}

const placeholders = (text: unknown) =>
  typeof text === 'string' ? [...text.matchAll(/\{[a-zA-Z0-9_]+\}/g)].map(([m]) => m).sort() : []

it.each(TREES_VALIDATION_KEYS)('%s has a German and an English text', (key) => {
  expect(textOf(de, key)).toEqual(expect.any(String))
  expect(textOf(en, key)).toEqual(expect.any(String))
})

it.each(TREES_VALIDATION_KEYS)('%s uses the same placeholders in both languages', (key) => {
  expect(placeholders(textOf(en, key))).toEqual(placeholders(textOf(de, key)))
})

it('words the not yet planted error in both languages', () => {
  const code = (catalog: Catalog) =>
    (catalog.errors as { code: { trees: { tree: { not_yet_planted: string } } } }).code.trees.tree
      .not_yet_planted
  expect(code(de)).toEqual(expect.any(String))
  expect(code(en)).toEqual(expect.any(String))
})
