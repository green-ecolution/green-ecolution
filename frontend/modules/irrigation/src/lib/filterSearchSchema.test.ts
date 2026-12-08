import { describe, it, expect } from 'vitest'
import { filterSearchSchema } from './filterSearchSchema'

describe('filterSearchSchema', () => {
  it('parses valid filter params', () => {
    const result = filterSearchSchema.parse({
      wateringStatuses: ['good', 'bad'],
      regions: ['0190a8e9-7c4f-7000-8000-000000000000'],
    })
    expect(result.wateringStatuses).toEqual(['good', 'bad'])
    expect(result.regions).toEqual(['0190a8e9-7c4f-7000-8000-000000000000'])
  })

  it('returns undefined for missing params', () => {
    const result = filterSearchSchema.parse({})
    expect(result.wateringStatuses).toBeUndefined()
    expect(result.regions).toBeUndefined()
  })

  it('drops invalid watering status values instead of throwing', () => {
    const result = filterSearchSchema.parse({ wateringStatuses: ['bogus'] })
    expect(result.wateringStatuses).toBeUndefined()
  })
})
