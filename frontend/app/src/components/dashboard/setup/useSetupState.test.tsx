import { act } from '@testing-library/react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { renderHookWithClient } from '@green-ecolution/module-kit/testing/utils'
import { DEMO_USER_ID } from '@green-ecolution/module-kit/lib/auth/scope/organizationScopeStore'
import {
  memoryKey,
  readMemory,
  resetMemoryCache,
  writeMemory,
  type SetupMemory,
} from './setupMemory'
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

afterEach(() => {
  localStorage.clear()
  resetMemoryCache()
})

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
    act(() => first.result.current?.markSeen('vehicle'))
    act(() => first.result.current?.markFinaleShown())
    expect(readMemory(keyOf('org-a'))?.finished).toBe(true)
    expect(first.result.current?.phase).toBe('finale')
    first.unmount()

    const second = renderHookWithClient(() => useSetupState())
    expect(second.result.current?.phase).toBe('hidden')
  })

  it('stores nothing finished before the finale shows, so leaving early brings it back', () => {
    remember('org-a', { seen: ['objects:alpha', 'station'] })
    state.steps = stepsWith('objects:alpha', 'station', 'vehicle')
    const first = renderHookWithClient(() => useSetupState())

    expect(first.result.current?.phase).toBe('finale')
    expect(readMemory(keyOf('org-a'))?.finished).toBe(false)
    first.unmount()

    const second = renderHookWithClient(() => useSetupState())
    expect(second.result.current?.phase).toBe('finale')
    expect(second.result.current?.celebrations).toEqual(['vehicle'])
  })

  it('hides a finale still celebrating its last step when the setup is dismissed, until undone', () => {
    remember('org-a', { seen: ['objects:alpha', 'station'] })
    state.steps = stepsWith('objects:alpha', 'station', 'vehicle')
    const { result } = renderHookWithClient(() => useSetupState())
    expect(result.current?.phase).toBe('finale')

    act(() => result.current?.dismiss())
    expect(result.current?.phase).toBe('hidden')

    act(() => result.current?.undoDismiss())
    expect(result.current?.phase).toBe('finale')
    expect(result.current?.celebrations).toEqual(['vehicle'])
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

  it('keeps a finale reached on the first visit up while its celebration is marked seen', () => {
    const { result, rerender } = renderHookWithClient(() => useSetupState())
    expect(result.current?.phase).toBe('setup')

    state.steps = stepsWith('objects:alpha', 'station', 'vehicle')
    rerender()
    expect(result.current?.phase).toBe('finale')

    act(() => result.current?.markSeen('objects:alpha'))
    act(() => result.current?.markSeen('vehicle'))
    expect(result.current?.phase).toBe('finale')
  })

  it('keeps a finale reached after the setup reopened for a new module', () => {
    remember('org-a', {
      seen: ['station', 'vehicle'],
      known: ['station', 'vehicle'],
      finished: true,
    })
    state.steps = stepsWith('station', 'vehicle')
    const { result, rerender } = renderHookWithClient(() => useSetupState())
    expect(result.current?.phase).toBe('setup')

    state.steps = stepsWith('objects:alpha', 'station', 'vehicle')
    rerender()
    expect(result.current?.phase).toBe('finale')
    expect(readMemory(keyOf('org-a'))?.finished).toBe(false)

    act(() => result.current?.markFinaleShown())
    expect(readMemory(keyOf('org-a'))?.finished).toBe(true)
    rerender()
    expect(result.current?.phase).toBe('finale')
  })

  it('undoes the dismissal in the organization that was closed after the scope changed', () => {
    const { result, rerender } = renderHookWithClient(() => useSetupState())
    const closedIn = result.current
    act(() => closedIn?.dismiss())

    state.orgId = 'org-b'
    rerender()
    act(() => closedIn?.undoDismiss())

    expect(readMemory(keyOf('org-a'))?.dismissed).toBe(false)
    expect(readMemory(keyOf('org-b'))?.dismissed).toBe(false)
    expect(result.current?.phase).toBe('setup')
  })

  it('keeps a finale up that follows a reopen during the same visit', () => {
    remember('org-a', {
      seen: ['station', 'vehicle'],
      known: ['station', 'vehicle'],
      finished: true,
    })
    state.steps = stepsWith('station', 'vehicle').filter(({ key }) => key !== 'objects:alpha')
    const { result, rerender } = renderHookWithClient(() => useSetupState())
    expect(result.current?.phase).toBe('hidden')

    state.steps = stepsWith('station', 'vehicle')
    rerender()
    expect(result.current?.phase).toBe('setup')

    state.steps = stepsWith('objects:alpha', 'station', 'vehicle')
    rerender()
    expect(result.current?.phase).toBe('finale')
    rerender()
    expect(result.current?.phase).toBe('finale')
  })

  describe('for an organization that is already set up', () => {
    const sensorDone: SetupStep = {
      key: 'sensor',
      done: true,
      known: true,
      optional: true,
      allowed: true,
      titleKey: 'dashboard:setup.sensor.title',
      textKey: 'dashboard:setup.sensor.text',
    }
    const withoutModule = () => [
      ...stepsWith('station', 'vehicle').filter(({ key }) => key !== 'objects:alpha'),
      sensorDone,
    ]

    it('stores a finished memory on the first visit and shows nothing', () => {
      state.steps = withoutModule()
      const { result } = renderHookWithClient(() => useSetupState())

      expect(result.current?.phase).toBe('hidden')
      expect(readMemory(keyOf('org-a'))).toEqual({
        seen: ['station', 'vehicle', 'sensor'],
        known: ['station', 'vehicle'],
        dismissed: false,
        finished: true,
      })
    })

    it('stores nothing while the steps are unknown or a step is pending', () => {
      state.steps = undefined
      const { rerender } = renderHookWithClient(() => useSetupState())
      expect(readMemory(keyOf('org-a'))).toBeNull()

      state.steps = stepsWith('station').map((step) => ({ ...step, allowed: false }))
      rerender()
      expect(readMemory(keyOf('org-a'))).toBeNull()
    })

    it('announces a module switched on later without celebrating, then reaches the finale', () => {
      state.steps = withoutModule()
      renderHookWithClient(() => useSetupState()).unmount()

      state.steps = [...stepsWith('station', 'vehicle'), sensorDone]
      const { result, rerender } = renderHookWithClient(() => useSetupState())
      expect(result.current?.phase).toBe('setup')
      expect(result.current?.announcements).toEqual(['objects:alpha'])
      expect(result.current?.celebrations).toEqual([])

      act(() => result.current?.markAnnounced('objects:alpha'))
      state.steps = [...stepsWith('objects:alpha', 'station', 'vehicle'), sensorDone]
      rerender()
      expect(result.current?.phase).toBe('finale')
      expect(result.current?.celebrations).toEqual(['objects:alpha'])
    })
  })

  it('keeps the announcement of a module that arrives with the finale', () => {
    remember('org-a', { seen: ['station', 'vehicle'], known: ['station', 'vehicle'] })
    state.steps = stepsWith('objects:alpha', 'station', 'vehicle')
    const { result } = renderHookWithClient(() => useSetupState())

    expect(result.current?.phase).toBe('finale')
    expect(result.current?.announcements).toEqual(['objects:alpha'])
    expect(readMemory(keyOf('org-a'))).toMatchObject({
      finished: false,
      known: ['station', 'vehicle'],
    })

    act(() => result.current?.markAnnounced('objects:alpha'))
    expect(result.current?.announcements).toEqual([])
    expect(result.current?.celebrations).toEqual(['objects:alpha'])
    expect(result.current?.phase).toBe('finale')

    act(() => result.current?.markSeen('objects:alpha'))
    act(() => result.current?.markFinaleShown())
    expect(readMemory(keyOf('org-a'))).toMatchObject({
      finished: true,
      known: ['objects:alpha', 'station', 'vehicle'],
    })
    expect(result.current?.phase).toBe('finale')
  })
})
