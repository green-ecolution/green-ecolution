import { expect, it } from 'vitest'
import { switchLanguage } from '@green-ecolution/module-kit/lib/i18n/instance'
import { translateIssueNow } from '@green-ecolution/module-kit/lib/i18n/validation'
import de from '../locales/de/waste.json'
import en from '../locales/en/waste.json'
import { WASTE_VALIDATION_KEYS } from './validationKeys'

type Catalog = Record<string, unknown>

function textOf(catalog: Catalog, key: string): unknown {
  return ['validation', ...key.split('.')].reduce<unknown>(
    (node, part) => (node as Catalog | undefined)?.[part],
    catalog,
  )
}

const placeholders = (text: unknown) =>
  typeof text === 'string' ? [...text.matchAll(/\{[a-zA-Z0-9_]+\}/g)].map(([m]) => m).sort() : []

it.each(WASTE_VALIDATION_KEYS)('%s has a German and an English text', (key) => {
  expect(textOf(de, key)).toEqual(expect.any(String))
  expect(textOf(en, key)).toEqual(expect.any(String))
})

it.each(WASTE_VALIDATION_KEYS)('%s uses the same placeholders in both languages', (key) => {
  expect(placeholders(textOf(en, key))).toEqual(placeholders(textOf(de, key)))
})

it.each([
  { lng: 'de', text: 'Voll-Schwelle muss zwischen 1 und 100 Prozent liegen.' },
  { lng: 'en', text: 'Full threshold must be between 1 and 100 percent.' },
] as const)('words an out-of-range full threshold in $lng', async ({ lng, text }) => {
  await switchLanguage(lng)
  try {
    expect(
      translateIssueNow(
        { key: 'waste.settings.full_threshold.outOfRange', params: { min: 1, max: 100 } },
        'waste',
      ),
    ).toBe(text)
  } finally {
    await switchLanguage('de')
  }
})
