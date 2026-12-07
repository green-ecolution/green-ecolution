import { beforeEach, describe, expect, it, vi } from 'vitest'
import { act, waitFor } from '@testing-library/react'
import { queryOptions } from '@tanstack/react-query'
import type { ValidationIssue } from '@green-ecolution/domain-wasm'
import { renderHookWithClient } from '../testing/utils'
import { settingsApi } from '../api/backendApi'
import {
  defineModuleSettings,
  moduleSettingsQuery,
  type SettingFieldSpec,
  type SettingFieldsDraft,
  type SettingFieldValues,
  useSettingFieldsDraft,
} from './settingFields'
import type { I18nKey } from './types'

const key = (name: string) => `settingsProbe:${name}` as I18nKey

const issue = (name: string): ValidationIssue => ({
  path: name,
  field: name,
  key: `${name}.range`,
  params: {},
})

const fields: SettingFieldSpec[] = [
  {
    name: 'amount',
    wireKey: 'amount_liters',
    label: key('amount.label'),
    description: key('amount.hint'),
    unit: key('amount.unit'),
    usual: key('amount.usual'),
    validate: (liters) =>
      Number.isInteger(liters) && liters >= 1 && liters <= 500 ? null : issue('amount'),
    min: () => 1,
    max: () => 500,
  },
  {
    name: 'holdHours',
    wireKey: 'hold_secs',
    label: key('hold.label'),
    description: key('hold.hint'),
    unit: key('hold.unit'),
    usual: key('hold.usual'),
    validate: (hours) =>
      Number.isFinite(hours) && hours >= 1 && hours <= 720 ? null : issue('hold'),
    min: () => 1,
    max: () => 720,
    scale: 3600,
  },
]

const values = (amount = 120, holdSecs = 86_400): SettingFieldValues => ({
  amount_liters: { value: amount, inheritedValue: 80 },
  hold_secs: { value: holdSecs, inheritedValue: 86_400 },
})

describe('useSettingFieldsDraft', () => {
  const read = vi.fn<() => Promise<SettingFieldValues>>()
  const save = vi.fn<(changes: Record<string, number>) => Promise<unknown>>()
  // Without structural sharing every refetch hands back a new object, as the
  // fingerprint has to cope with when a source maps its answer.
  const query = (orgId: string) =>
    queryOptions({
      queryKey: ['probe-settings', orgId],
      queryFn: () => read(),
      structuralSharing: false,
    })

  beforeEach(() => {
    vi.clearAllMocks()
    read.mockImplementation(() => Promise.resolve(values()))
    save.mockResolvedValue(undefined)
  })

  const renderDraft = ({ enabled = true, organizationId = (): string => 'nord' } = {}) =>
    renderHookWithClient(() =>
      useSettingFieldsDraft({
        fields,
        organizationId: organizationId(),
        enabled,
        query: query(organizationId()),
        save,
      }),
    )

  const loaded = async () => {
    const hook = renderDraft()
    await waitFor(() => expect(hook.result.current.loading).toBe(false))
    return hook
  }

  it('starts from the values in force, scaled to the shown unit, and is clean', async () => {
    const { result } = await loaded()

    expect(result.current.texts).toEqual({ amount: '120', holdHours: '24' })
    expect(result.current.values).toEqual(values())
    expect(result.current.dirty).toBe(false)
    expect(result.current.valid).toBe(true)
    expect(result.current.issues).toEqual({ amount: null, holdHours: null })
  })

  it('sends only the field that moved', async () => {
    const { result } = await loaded()

    act(() => result.current.setText('amount', '90'))
    expect(result.current.dirty).toBe(true)
    await act(() => result.current.save())

    expect(save).toHaveBeenCalledWith({ amount_liters: 90 })
  })

  it('converts the shown unit back to the wire unit', async () => {
    const { result } = await loaded()

    act(() => result.current.setText('holdHours', '24.5'))
    await act(() => result.current.save())

    expect(save).toHaveBeenCalledWith({ hold_secs: 88_200 })
  })

  it('sends the usual value as a plain number, the backend lets it follow again', async () => {
    const { result } = await loaded()

    act(() => result.current.setText('amount', '80'))
    await act(() => result.current.save())

    expect(save).toHaveBeenCalledWith({ amount_liters: 80 })
  })

  it('is not dirty when the typed value equals the server value', async () => {
    const { result } = await loaded()

    act(() => result.current.setText('holdHours', '24.0'))

    expect(result.current.dirty).toBe(false)
    await act(() => result.current.save())
    expect(save).not.toHaveBeenCalled()
  })

  it('is invalid and not dirty while a field is empty', async () => {
    const { result } = await loaded()

    act(() => result.current.setText('amount', ''))

    expect(result.current.issues.amount).not.toBeNull()
    expect(result.current.valid).toBe(false)
    expect(result.current.dirty).toBe(false)
    await act(() => result.current.save())
    expect(save).not.toHaveBeenCalled()
  })

  it('leaves a fractional text on an unscaled field to its validator, unrounded', async () => {
    const { result } = await loaded()

    act(() => result.current.setText('amount', '90.5'))

    expect(result.current.texts?.amount).toBe('90.5')
    expect(result.current.issues.amount).toEqual(issue('amount'))
    expect(result.current.valid).toBe(false)
    expect(result.current.dirty).toBe(false)
    await act(() => result.current.save())
    expect(save).not.toHaveBeenCalled()
  })

  it('is invalid and not dirty while a text is not numeric', async () => {
    const { result } = await loaded()

    act(() => result.current.setText('holdHours', 'abc'))

    expect(result.current.issues.holdHours).not.toBeNull()
    expect(result.current.valid).toBe(false)
    expect(result.current.dirty).toBe(false)
  })

  it('reports a value outside the range', async () => {
    const { result } = await loaded()

    act(() => result.current.setText('amount', '5000'))

    expect(result.current.issues.amount).toEqual(issue('amount'))
    expect(result.current.valid).toBe(false)
  })

  it('rejects a failed save and keeps the typed value', async () => {
    save.mockRejectedValue({ response: { status: 500 } })
    const { result } = await loaded()

    act(() => result.current.setText('holdHours', '48'))
    await act(async () => {
      await expect(result.current.save()).rejects.toBeDefined()
    })

    expect(result.current.texts?.holdHours).toBe('48')
  })

  // Every refetch hands back a new object; only a change in content may
  // replace what was typed.
  it('keeps a typed value when the settings come back unchanged', async () => {
    const { result, queryClient } = await loaded()

    const before = result.current.values

    act(() => result.current.setText('holdHours', '48'))
    await act(() => queryClient.refetchQueries({ queryKey: query('nord').queryKey }))

    await waitFor(() => expect(result.current.values).not.toBe(before))
    expect(read).toHaveBeenCalledTimes(2)
    expect(result.current.texts?.holdHours).toBe('48')
  })

  it('reloads the draft for another organization, even with equal values', async () => {
    let organizationId = 'nord'
    const { result, queryClient, rerender } = renderDraft({ organizationId: () => organizationId })
    await waitFor(() => expect(result.current.loading).toBe(false))
    queryClient.setQueryData(query('sued').queryKey, values())

    act(() => result.current.setText('holdHours', '48'))
    organizationId = 'sued'
    rerender()

    expect(result.current.texts?.holdHours).toBe('24')
    expect(result.current.dirty).toBe(false)
  })

  it('takes over a value that changed on the server', async () => {
    const { result, queryClient } = await loaded()

    act(() => result.current.setText('holdHours', '48'))
    act(() => {
      queryClient.setQueryData(query('nord').queryKey, values(120, 259_200))
    })

    await waitFor(() => expect(result.current.texts?.holdHours).toBe('72'))
  })

  it('drops the edits on reset', async () => {
    const { result } = await loaded()

    act(() => result.current.setText('holdHours', '48'))
    act(() => result.current.reset())

    expect(result.current.dirty).toBe(false)
    expect(result.current.texts?.holdHours).toBe('24')
  })

  it('asks nothing while disabled', () => {
    const { result } = renderDraft({ enabled: false })

    expect(read).not.toHaveBeenCalled()
    expect(result.current.loading).toBe(true)
    expect(result.current.dirty).toBe(false)
  })

  it('reports a failed load', async () => {
    read.mockRejectedValue(new Error('down'))
    const { result } = renderDraft()

    await waitFor(() => expect(result.current.loadError).toBeInstanceOf(Error))
    expect(result.current.loading).toBe(true)
  })
})

describe('defineModuleSettings', () => {
  const getModuleSettings = vi.spyOn(settingsApi, 'getModuleSettings')
  const updateModuleSettings = vi.spyOn(settingsApi, 'updateModuleSettings')
  const section = defineModuleSettings({ moduleKey: 'probe', fields })
  // The manifest slot erases the draft type; the page hands it back unchanged.
  const useDraft = (orgId: string, enabled: boolean) =>
    section.useDraft(orgId, { enabled }) as SettingFieldsDraft

  /** As the generic module settings endpoint answers. */
  const wire = (amount = 120, holdSecs = 86_400) => ({
    amount_liters: { value: amount, inheritedValue: 80, unit: 'l' },
    hold_secs: { value: holdSecs, inheritedValue: 86_400, unit: 's' },
    undeclared: { value: 'x', inheritedValue: 'y', unit: '' },
  })

  beforeEach(() => vi.clearAllMocks())

  const loaded = async () => {
    getModuleSettings.mockResolvedValue(wire())
    const hook = renderHookWithClient(() => useDraft('nord', true))
    await waitFor(() => expect(hook.result.current.loading).toBe(false))
    return hook
  }

  it('reads the declared fields of the module settings', async () => {
    const { result, queryClient } = await loaded()

    expect(getModuleSettings).toHaveBeenCalledWith({ orgId: 'nord', moduleKey: 'probe' })
    expect(queryClient.getQueryData(['organizations', 'nord', 'settings', 'probe'])).toEqual(
      values(),
    )
    expect(result.current.dirty).toBe(false)
  })

  it('saves the moved fields by wire key and reloads the settings', async () => {
    updateModuleSettings.mockResolvedValue(wire(120, 88_200))
    const { result, queryClient } = await loaded()
    const invalidate = vi.spyOn(queryClient, 'invalidateQueries')

    act(() => result.current.setText('holdHours', '24.5'))
    await act(() => result.current.save())

    expect(updateModuleSettings).toHaveBeenCalledWith({
      orgId: 'nord',
      moduleKey: 'probe',
      requestBody: { hold_secs: 88_200 },
    })
    expect(invalidate).toHaveBeenCalledWith({
      queryKey: ['organizations', 'nord', 'settings', 'probe'],
    })
  })

  it('reloads the settings after a failed save as well', async () => {
    updateModuleSettings.mockRejectedValue({ response: { status: 500 } })
    const { result, queryClient } = await loaded()
    const invalidate = vi.spyOn(queryClient, 'invalidateQueries')

    act(() => result.current.setText('amount', '95'))
    await act(async () => {
      await expect(result.current.save()).rejects.toBeDefined()
    })

    expect(invalidate).toHaveBeenCalledWith({
      queryKey: ['organizations', 'nord', 'settings', 'probe'],
    })
  })

  it('asks nothing while the module is off in the organization', () => {
    const { result } = renderHookWithClient(() => useDraft('nord', false))

    expect(getModuleSettings).not.toHaveBeenCalled()
    expect(result.current.loading).toBe(true)
  })

  it('fails the load when a declared field is missing', async () => {
    getModuleSettings.mockResolvedValue({ amount_liters: wire().amount_liters })
    const { result } = renderHookWithClient(() => useDraft('nord', true))

    await waitFor(() => expect(result.current.loadError).toBeInstanceOf(Error))
  })

  it('keys its query below the core settings of the organization', () => {
    expect(moduleSettingsQuery('probe', ['amount_liters'], 'nord').queryKey).toEqual([
      'organizations',
      'nord',
      'settings',
      'probe',
    ])
  })
})
