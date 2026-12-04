import { describe, expect, it } from 'vitest'
import { probeManifest } from '../testing/planningManifest'
import type {
  DashboardAttentionResponse,
  DashboardFigureResponse,
} from '@green-ecolution/backend-client'
import { attentionSlotFor, attentionTargetId, figureSlotFor } from './dashboard'
import type { I18nKey, ModuleDashboard, ModuleManifest } from './types'

const withoutMap = (key: string): ModuleManifest => ({ ...probeManifest(key), planning: undefined })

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
