import { describe, expect, it } from 'vitest'
import type { I18nKey } from '../../modules/types'
import { colorExpression } from './coloring'

describe('colorExpression', () => {
  it('matches every entry of every group and falls back to the fallback color', () => {
    expect(
      colorExpression({
        property: 'state',
        fallback: '#999',
        groups: [
          [
            { value: 'a', color: '#111', labelKey: 'x:a' as I18nKey },
            { value: 'b', color: '#222', labelKey: 'x:b' as I18nKey },
          ],
          [{ value: 'c', color: '#333', labelKey: 'x:c' as I18nKey }],
        ],
      }),
    ).toEqual(['match', ['get', 'state'], 'a', '#111', 'b', '#222', 'c', '#333', '#999'])
  })

  it('colors everything with the fallback when no entry is declared', () => {
    expect(colorExpression({ property: 'state', fallback: '#999', groups: [] })).toEqual([
      'to-color',
      '#999',
    ])
  })
})
