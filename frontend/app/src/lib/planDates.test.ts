import { afterEach, describe, expect, it } from 'vitest'
import { de } from 'date-fns/locale'
import { PlanStatus } from '@green-ecolution/backend-client'
import { formatBoardDate } from '@/components/plan/board/format'
import type { PlanForm } from '@green-ecolution/module-kit/schema/planSchema'
import { toPlanCreateRequest, toPlanFormUpdateRequest } from './plans'

const originalZone = process.env.TZ

// Node re-reads TZ on assignment, so each test runs in the zone it sets.
const inZone = (zone: string) => {
  process.env.TZ = zone
}

afterEach(() => {
  if (originalZone === undefined) delete process.env.TZ
  else process.env.TZ = originalZone
})

const formOn = (date: Date): PlanForm => ({
  module: 'alpha',
  date,
  description: '',
  transporterId: 'v-1',
  transporterTankUsed: true,
  stopIds: [],
  status: PlanStatus.Planned,
  driverIds: [],
  startPointName: '',
})

describe('plan dates as calendar days', () => {
  it('saves the day picked east of UTC as that day', () => {
    inZone('Europe/Berlin')
    const pickedDay = new Date(2026, 11, 4)
    expect(pickedDay.toISOString()).toBe('2026-12-03T23:00:00.000Z')

    expect(toPlanCreateRequest(formOn(pickedDay)).date).toBe('2026-12-04T00:00:00.000Z')
    expect(toPlanFormUpdateRequest(formOn(pickedDay)).date).toBe('2026-12-04T00:00:00.000Z')
  })

  it('shows a stored day west of UTC as that day', () => {
    inZone('America/New_York')
    expect(new Date('2026-12-04T00:00:00Z').getDate()).toBe(3)

    expect(formatBoardDate('2026-12-04T00:00:00Z', de)).toMatch(/^Fr, 4\. Dezember/)
  })
})
