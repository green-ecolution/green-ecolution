import { describe, it, expect, vi, beforeEach } from 'vitest'
import { act, waitFor } from '@testing-library/react'
import { isOrganizationModulesQuery } from '@green-ecolution/module-kit/api/queries'
import { renderHookWithClient } from '@green-ecolution/module-kit/testing/utils'
import {
  useSettingsMutations,
  useSettingsSave,
  useUpdateOrganizationModules,
} from './useSettingsMutations'

const updateOrganizationSettings = vi.fn()
const updateOrganizationModules = vi.fn()

vi.mock('@green-ecolution/module-kit/api/backendApi', async () => ({
  ...(await vi.importActual<typeof import('@green-ecolution/module-kit/api/backendApi')>(
    '@green-ecolution/module-kit/api/backendApi',
  )),
  settingsApi: {
    updateOrganizationSettings: (...args: unknown[]) =>
      updateOrganizationSettings(...args) as unknown,
  },
  moduleApi: {
    updateOrganizationModules: (...args: unknown[]) =>
      updateOrganizationModules(...args) as unknown,
  },
}))

const showToast = vi.fn()
vi.mock('@green-ecolution/module-kit/hooks/createToast', () => ({ default: () => showToast }))

describe('useSettingsMutations', () => {
  beforeEach(() => vi.clearAllMocks())

  it('sends the update request for the given organization', async () => {
    updateOrganizationSettings.mockResolvedValue({})
    const { result, queryClient } = renderHookWithClient(() => useSettingsMutations())
    const invalidate = vi.spyOn(queryClient, 'invalidateQueries')

    await act(() =>
      result.current.updateSettings.mutateAsync({
        orgId: 'org-1',
        body: { defectStreak: 4 },
      }),
    )

    expect(updateOrganizationSettings).toHaveBeenCalledWith({
      orgId: 'org-1',
      organizationSettingsUpdateRequest: { defectStreak: 4 },
    })
    expect(invalidate).toHaveBeenCalledWith({ queryKey: ['organizations', 'org-1', 'settings'] })
    expect(invalidate).toHaveBeenCalledWith({ queryKey: ['users', 'me', 'map-view'] })
    // The page reports one outcome for every part it saved.
    expect(showToast).not.toHaveBeenCalled()
  })
})

describe('useUpdateOrganizationModules', () => {
  beforeEach(() => vi.clearAllMocks())

  it('sends the switches and reloads the active modules', async () => {
    updateOrganizationModules.mockResolvedValue({ modules: [] })
    const { result, queryClient } = renderHookWithClient(() => useUpdateOrganizationModules())
    const invalidate = vi.spyOn(queryClient, 'invalidateQueries')

    await act(() => result.current.mutateAsync({ orgId: 'org-1', modules: { alpha: false } }))

    expect(updateOrganizationModules).toHaveBeenCalledWith({
      orgId: 'org-1',
      organizationModulesUpdateRequest: { modules: { alpha: false } },
    })
    // Navigation and the module route guards read the `modules` root.
    expect(invalidate).toHaveBeenCalledWith({ queryKey: ['modules'] })
    expect(invalidate).toHaveBeenCalledWith({ predicate: isOrganizationModulesQuery })
  })

  it('marks the cached active modules stale so the next visit refetches them', async () => {
    updateOrganizationModules.mockResolvedValue({ modules: [] })
    const { result, queryClient } = renderHookWithClient(() => useUpdateOrganizationModules())
    queryClient.setQueryDefaults(['modules'], { gcTime: Infinity })
    queryClient.setQueryData(['modules'], { modules: [] })

    await act(() => result.current.mutateAsync({ orgId: 'org-1', modules: { alpha: true } }))

    expect(queryClient.getQueryState(['modules'])?.isInvalidated).toBe(true)
  })

  it('marks the cached switches of a sub-organization stale after the tenant switch', async () => {
    updateOrganizationModules.mockResolvedValue({ modules: [] })
    const { result, queryClient } = renderHookWithClient(() => useUpdateOrganizationModules())
    // The test client collects unobserved queries at once; without this the
    // seeded answer may be gone before the assertion reads its state.
    queryClient.setQueryDefaults(['organizations', 'sub-1', 'modules'], { gcTime: Infinity })
    queryClient.setQueryData(['organizations', 'sub-1', 'modules'], { modules: [] })

    await act(() => result.current.mutateAsync({ orgId: 'tenant', modules: { alpha: false } }))

    expect(queryClient.getQueryState(['organizations', 'sub-1', 'modules'])?.isInvalidated).toBe(
      true,
    )
  })

  it('reloads after a failure too, since another tab may have moved the switches', async () => {
    updateOrganizationModules.mockRejectedValue({ response: { status: 409 } })
    const { result, queryClient } = renderHookWithClient(() => useUpdateOrganizationModules())
    const invalidate = vi.spyOn(queryClient, 'invalidateQueries')

    await act(async () => {
      await expect(
        result.current.mutateAsync({ orgId: 'org-1', modules: { alpha: false } }),
      ).rejects.toBeDefined()
    })

    expect(invalidate).toHaveBeenCalledWith({ predicate: isOrganizationModulesQuery })
  })
})

describe('useSettingsSave', () => {
  beforeEach(() => vi.clearAllMocks())

  it('reports success once, after every part went through', async () => {
    const { result } = renderHookWithClient(() => useSettingsSave())
    const first = vi.fn().mockResolvedValue(undefined)
    const second = vi.fn().mockResolvedValue(undefined)

    await act(() => result.current.save([[first, second]]))

    expect(first).toHaveBeenCalledTimes(1)
    expect(second).toHaveBeenCalledTimes(1)
    expect(showToast).toHaveBeenCalledTimes(1)
    expect(showToast).toHaveBeenCalledWith('Einstellungen gespeichert')
  })

  it('still sends the other parts when one fails, and reports the error', async () => {
    const { result } = renderHookWithClient(() => useSettingsSave())
    const failing = vi.fn().mockRejectedValue({ response: { status: 500 } })
    const other = vi.fn().mockResolvedValue(undefined)
    const later = vi.fn().mockResolvedValue(undefined)

    await act(() => result.current.save([[failing, other], [later]]))

    expect(other).toHaveBeenCalled()
    expect(later).toHaveBeenCalled()
    expect(showToast).toHaveBeenCalledTimes(1)
    expect(showToast).toHaveBeenCalledWith(
      'Die Einstellungen konnten nicht gespeichert werden.',
      'error',
    )
  })

  it('starts a phase only after the one before has settled', async () => {
    const { result } = renderHookWithClient(() => useSettingsSave())
    const order: string[] = []
    let finishFirst: () => void = () => undefined
    const first = vi.fn(
      () =>
        new Promise<void>((resolve) => {
          finishFirst = () => {
            order.push('first')
            resolve()
          }
        }),
    )
    const second = vi.fn(() => {
      order.push('second')
      return Promise.resolve()
    })

    let saving: Promise<void> = Promise.resolve()
    act(() => {
      saving = result.current.save([[first], [second]])
    })
    await waitFor(() => expect(first).toHaveBeenCalled())
    expect(second).not.toHaveBeenCalled()
    expect(result.current.pending).toBe(true)

    await act(async () => {
      finishFirst()
      await saving
    })
    expect(order).toEqual(['first', 'second'])
    expect(result.current.pending).toBe(false)
  })

  it('does nothing without a part to save', async () => {
    const { result } = renderHookWithClient(() => useSettingsSave())

    await act(() => result.current.save([[], []]))

    expect(showToast).not.toHaveBeenCalled()
  })
})
