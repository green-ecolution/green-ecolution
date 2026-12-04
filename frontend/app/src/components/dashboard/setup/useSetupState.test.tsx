import { act } from '@testing-library/react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { renderHookWithClient } from '@green-ecolution/module-kit/testing/utils'
import { DEMO_USER_ID } from '@green-ecolution/module-kit/lib/auth/scope/organizationScopeStore'
import { memoryKey, readMemory, writeMemory, type SetupMemory } from './setupMemory'
import type { SetupStep, SetupStepKey } from './setupSteps'
import { useSetupState } from './useSetupState'

const state = vi.hoisted(() => ({
  steps: undefined as SetupStep[] | undefined,
  orgId: undefined as string | null | undefined,
}))

vi.mock('./useSetupSteps', () => ({ useSetupSteps: () => state.steps }))
vi.mock('@/lib/auth/scope/settingsOrganization', () => ({
  useSettingsHomeOrganizationId: () => state.orgId,
}))
vi.mock('@green-ecolution/module-kit/lib/auth/runtimeConfig', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@green-ecolution/module-kit/lib/auth/runtimeConfig')>()),
  readAuthBypass: () => true,
}))

const stepsWith = (...done: SetupStepKey[]): SetupStep[] =>
  (['objects:alpha', 'station', 'vehicle'] as const).map((key) => ({
    key,
    done: done.includes(key),
    known: true,
    optional: false,
    allowed: true,
    titleKey: 'dashboard:setup.station.title',
    textKey: 'dashboard:setup.station.text',
    ...(key === 'objects:alpha' ? { module: 'alpha' } : {}),
  }))

const keyOf = (orgId: string) => memoryKey(DEMO_USER_ID, orgId)

const remember = (orgId: string, memory: Partial<SetupMemory>) =>
  writeMemory(keyOf(orgId), {
    seen: [],
    known: ['objects:alpha', 'station', 'vehicle'],
    dismissed: false,
    finished: false,
    ...memory,
  })

beforeEach(() => {
  state.steps = stepsWith('station')
  state.orgId = 'org-a'
})

afterEach(() => localStorage.clear())

describe('useSetupState', () => {
  it('waits for the organization and the steps', () => {
    state.orgId = undefined
    const { result, rerender } = renderHookWithClient(() => useSetupState())
    expect(result.current).toBeUndefined()

    state.orgId = 'org-a'
    state.steps = undefined
    rerender()
    expect(result.current).toBeUndefined()
  })

  it('creates the memory on the first visit without celebrating', () => {
    const { result } = renderHookWithClient(() => useSetupState())

    expect(result.current?.phase).toBe('setup')
    expect(result.current?.celebrations).toEqual([])
    expect(readMemory(keyOf('org-a'))).toMatchObject({
      seen: ['station'],
      known: ['objects:alpha', 'station', 'vehicle'],
    })
  })

  it('switches to the memory of another organization and carries no celebration over', () => {
    remember('org-a', { seen: [] })
    const { result, rerender } = renderHookWithClient(() => useSetupState())
    expect(result.current?.celebrations).toEqual(['station'])

    state.orgId = 'org-b'
    rerender()

    expect(result.current?.phase).toBe('setup')
    expect(result.current?.celebrations).toEqual([])
    expect(readMemory(keyOf('org-b'))?.seen).toEqual(['station'])
    expect(readMemory(keyOf('org-a'))?.seen).toEqual([])
  })

  it('celebrates a step until it is marked seen', () => {
    remember('org-a', { seen: [] })
    const { result } = renderHookWithClient(() => useSetupState())

    act(() => result.current?.markSeen('station'))

    expect(result.current?.celebrations).toEqual([])
    expect(readMemory(keyOf('org-a'))?.seen).toEqual(['station'])
  })

  it('restores the setup when a dismissal is undone', () => {
    const { result } = renderHookWithClient(() => useSetupState())

    act(() => result.current?.dismiss())
    expect(result.current?.phase).toBe('hidden')
    expect(readMemory(keyOf('org-a'))?.dismissed).toBe(true)

    act(() => result.current?.undoDismiss())
    expect(result.current?.phase).toBe('setup')
  })

  it('reports the dismissal and undoes it through the state read before it', () => {
    const { result } = renderHookWithClient(() => useSetupState())
    const beforeClosing = result.current
    expect(beforeClosing?.dismissed).toBe(false)

    act(() => beforeClosing?.dismiss())
    expect(result.current?.dismissed).toBe(true)

    // A toast action keeps the functions of the render that showed it.
    act(() => beforeClosing?.undoDismiss())
    expect(result.current?.dismissed).toBe(false)
    expect(result.current?.phase).toBe('setup')
  })

  it('keeps the finale up for the visit and hides the setup on the next one', () => {
    remember('org-a', { seen: ['objects:alpha', 'station'] })
    state.steps = stepsWith('objects:alpha', 'station', 'vehicle')
    const first = renderHookWithClient(() => useSetupState())

    expect(first.result.current?.phase).toBe('finale')
    expect(readMemory(keyOf('org-a'))?.finished).toBe(true)
    act(() => first.result.current?.markSeen('vehicle'))
    expect(first.result.current?.phase).toBe('finale')
    first.unmount()

    const second = renderHookWithClient(() => useSetupState())
    expect(second.result.current?.phase).toBe('hidden')
  })

  it('ends the finale when it is closed', () => {
    remember('org-a', { seen: ['station'] })
    state.steps = stepsWith('objects:alpha', 'station', 'vehicle')
    const { result } = renderHookWithClient(() => useSetupState())

    act(() => result.current?.finish())

    expect(result.current?.phase).toBe('hidden')
  })

  it('reaches the finale when fresh totals replace the cached ones during the visit', () => {
    remember('org-a', { seen: ['objects:alpha', 'station'] })
    state.steps = stepsWith('objects:alpha', 'station')
    const { result, rerender } = renderHookWithClient(() => useSetupState())
    expect(result.current?.phase).toBe('setup')

    state.steps = stepsWith('objects:alpha', 'station', 'vehicle')
    rerender()

    expect(result.current?.phase).toBe('finale')
    expect(result.current?.celebrations).toEqual(['vehicle'])
  })

  it('announces a new module and remembers the announcement', () => {
    remember('org-a', { seen: ['station'], known: ['station', 'vehicle'] })
    const { result } = renderHookWithClient(() => useSetupState())
    expect(result.current?.announcements).toEqual(['objects:alpha'])

    act(() => result.current?.markAnnounced('objects:alpha'))

    expect(result.current?.announcements).toEqual([])
  })
})
