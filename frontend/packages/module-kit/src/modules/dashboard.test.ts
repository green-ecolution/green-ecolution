import { describe, expect, it } from 'vitest'
import { probeManifest } from '../testing/planningManifest'
import type {
  DashboardAttentionResponse,
  DashboardFigureResponse,
} from '@green-ecolution/backend-client'
import {
  attentionSlotFor,
  attentionTargetId,
  cardDescriptionKeys,
  coreCardsShown,
  figureSlotFor,
} from './dashboard'
import type { I18nKey, ModuleDashboard, ModuleManifest } from './types'

const withoutMap = (key: string): ModuleManifest => ({ ...probeManifest(key), planning: undefined })

const withMap = (key: string, cardDescriptionKey?: string) =>
  ({ ...withoutMap(key), map: { cardDescriptionKey } }) as unknown as ModuleManifest

const withPlanText = (key: string) =>
  probeManifest(key, { cardDescriptionKey: `${key}:plansText` as I18nKey })

describe('cardDescriptionKeys', () => {
  it('keeps the core texts without a module phrasing them', () => {
    expect(cardDescriptionKeys([probeManifest('probe')])).toEqual({
      map: undefined,
      plans: undefined,
    })
  })

  it('takes the wording of a module that both draws on the map and plans', () => {
    const both = {
      ...probeManifest('a', { cardDescriptionKey: 'a:plansText' as I18nKey }),
      map: { cardDescriptionKey: 'a:mapText' },
    } as unknown as ModuleManifest
    expect(cardDescriptionKeys([both])).toEqual({ map: 'a:mapText', plans: 'a:plansText' })
  })

  it('uses the text of the only module that draws on the map', () => {
    expect(cardDescriptionKeys([withMap('a', 'a:mapText'), withoutMap('b')]).map).toBe('a:mapText')
  })

  it('keeps the core text when two modules draw on the map', () => {
    expect(
      cardDescriptionKeys([withMap('a', 'a:mapText'), withMap('b', 'b:mapText')]).map,
    ).toBeUndefined()
  })

  it('keeps the core text when only one of two map modules words the card', () => {
    expect(cardDescriptionKeys([withMap('a', 'a:mapText'), withMap('b')]).map).toBeUndefined()
  })

  it('uses the text of the only module that plans', () => {
    expect(cardDescriptionKeys([withPlanText('a'), withoutMap('b')]).plans).toBe('a:plansText')
  })

  it('keeps the core text when two modules plan', () => {
    expect(cardDescriptionKeys([withPlanText('a'), withPlanText('b')]).plans).toBeUndefined()
  })

  it('keeps the core text when only one of two planning modules words the card', () => {
    expect(cardDescriptionKeys([withPlanText('a'), probeManifest('b')]).plans).toBeUndefined()
  })
})

describe('coreCardsShown', () => {
  it('drops the map and plan cards without a module behind them', () => {
    expect(coreCardsShown([])).toEqual({ map: false, plans: false })
  })

  it('shows the plan card for a planning module without a map', () => {
    expect(coreCardsShown([probeManifest('probe')])).toEqual({ map: false, plans: true })
  })

  it('shows both for a module that draws on the map and plans', () => {
    expect(coreCardsShown([{ ...probeManifest('probe'), map: {} } as ModuleManifest])).toEqual({
      map: true,
      plans: true,
    })
  })
})

const Icon = () => null

const moduleDashboard: ModuleDashboard = {
  figures: {
    dry: { labelKey: 'a:figure' as I18nKey, icon: Icon, link: { to: '/a' } },
  },
  attention: {
    dry: {
      icon: Icon,
      kindLabelKey: 'a:kind' as I18nKey,
      reasonKey: 'a:reason' as I18nKey,
      link: (id) => ({ to: '/a/$id', params: { id } }),
    },
  },
}

const withDashboard = (key: string): ModuleManifest => ({
  ...withoutMap(key),
  dashboard: moduleDashboard,
})

const figure = (module: string | null, kind: string): DashboardFigureResponse => ({
  module,
  kind,
  count: 1,
})

const attention = (
  module: string | null,
  reasonCode: string,
  extra: Partial<DashboardAttentionResponse> = {},
): DashboardAttentionResponse => ({
  module,
  reasonCode,
  reasonValues: {},
  label: 'x',
  organizationId: 'org',
  severity: 'warning',
  weight: 0.5,
  ...extra,
})

describe('figureSlotFor', () => {
  it('a row of an unknown module has no slot', () => {
    expect(figureSlotFor([withDashboard('a')], figure('ghost', 'dry'))).toBeUndefined()
  })

  it('a core row resolves to the core slot', () => {
    expect(figureSlotFor([], figure(null, 'sensor_offline'))?.link.to).toBe('/sensors')
  })

  it('a module row resolves through its manifest', () => {
    expect(figureSlotFor([withDashboard('a')], figure('a', 'dry'))).toBe(
      moduleDashboard.figures?.dry,
    )
  })

  it('a prototype key has no slot', () => {
    expect(figureSlotFor([withDashboard('a')], figure('a', 'constructor'))).toBeUndefined()
    expect(figureSlotFor([], figure(null, 'constructor'))).toBeUndefined()
    expect(attentionSlotFor([], attention(null, 'constructor'))).toBeUndefined()
  })

  it('a module without a dashboard has no slot', () => {
    expect(figureSlotFor([withoutMap('a')], figure('a', 'dry'))).toBeUndefined()
    expect(attentionSlotFor([withoutMap('a')], attention('a', 'dry'))).toBeUndefined()
  })

  it('an unknown kind has no slot', () => {
    expect(figureSlotFor([withDashboard('a')], figure('a', 'nope'))).toBeUndefined()
    expect(figureSlotFor([], figure(null, 'nope'))).toBeUndefined()
  })
})

describe('attentionSlotFor', () => {
  it('a row of an unknown module has no slot', () => {
    expect(attentionSlotFor([withDashboard('a')], attention('ghost', 'dry'))).toBeUndefined()
  })

  it('a core row resolves to the core slot and links to the sensor', () => {
    const slot = attentionSlotFor([], attention(null, 'sensor_offline'))
    expect(slot?.link('EUI-1')).toEqual({ to: '/sensors/$sensorId', params: { sensorId: 'EUI-1' } })
    expect(attentionSlotFor([], attention(null, 'sensor_suspect'))).toBeDefined()
  })

  it('a module row resolves through its manifest', () => {
    expect(attentionSlotFor([withDashboard('a')], attention('a', 'dry'))).toBe(
      moduleDashboard.attention?.dry,
    )
  })

  it('an unknown reason code has no slot', () => {
    expect(attentionSlotFor([withDashboard('a')], attention('a', 'nope'))).toBeUndefined()
  })
})

describe('attentionTargetId', () => {
  it('prefers the target id, then the sensor id', () => {
    const target = { module: 'a', kind: 'k', id: 'uuid' }
    expect(attentionTargetId(attention('a', 'dry', { target }))).toBe('uuid')
    expect(attentionTargetId(attention(null, 'sensor_offline', { sensorId: 'EUI-1' }))).toBe(
      'EUI-1',
    )
    expect(attentionTargetId(attention(null, 'sensor_offline'))).toBeUndefined()
  })
})
