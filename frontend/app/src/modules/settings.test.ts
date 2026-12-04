import { describe, expect, it } from 'vitest'
import { numberSetting } from './settings'

describe('numberSetting', () => {
  const fields = {
    demand: { value: 120, inheritedValue: 80, unit: 'l' },
    label: { value: 'x', inheritedValue: 'y', unit: '' },
  }

  it('reads value and inherited value of a numeric field', () => {
    expect(numberSetting(fields, 'demand')).toEqual({ value: 120, inheritedValue: 80 })
  })

  it('refuses a field the response does not carry', () => {
    expect(() => numberSetting(fields, 'missing')).toThrow('missing')
  })

  it('refuses a field that is no number', () => {
    expect(() => numberSetting(fields, 'label')).toThrow('label')
  })
})
