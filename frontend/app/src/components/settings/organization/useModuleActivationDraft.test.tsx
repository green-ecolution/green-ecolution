import { describe, it, expect, beforeEach, vi } from 'vitest'
import { act, waitFor } from '@testing-library/react'
import { renderHookWithClient } from '@green-ecolution/module-kit/testing/utils'
import {
  moduleApi,
  type OrganizationModuleResponse,
  type OrganizationModulesResponse,
} from '@green-ecolution/module-kit/api/backendApi'
import { useModuleActivationDraft } from './useModuleActivationDraft'

const getOrganizationModules = vi.spyOn(moduleApi, 'getOrganizationModules')
const updateOrganizationModules = vi.spyOn(moduleApi, 'updateOrganizationModules')

const modules = (rows: Partial<OrganizationModuleResponse>[]): OrganizationModulesResponse => ({
  modules: rows.map((row) => ({
    key: 'alpha',
    kind: 'task',
    ownEnabled: row.enabled ?? true,
    requiredBy: [],
    enabled: true,
    switchable: true,
    ...row,
  })),
})

const serve = async (data: OrganizationModulesResponse) => {
  getOrganizationModules.mockResolvedValue(data)
  updateOrganizationModules.mockResolvedValue(data)
  const hook = renderHookWithClient(() => useModuleActivationDraft('nord', { enabled: true }))
  await waitFor(() => expect(hook.result.current.loading).toBe(false))
  return hook
}

const sent = (body: Record<string, boolean>) => ({
  orgId: 'nord',
  organizationModulesUpdateRequest: { modules: body },
})

describe('useModuleActivationDraft', () => {
  beforeEach(() => vi.clearAllMocks())

  it('lists every released module with its state and whether it is switchable', async () => {
    const { result } = await serve(
      modules([{ key: 'a' }, { key: 'b', enabled: false, switchable: false }]),
    )
    expect(result.current.rows).toEqual([
      { key: 'a', kind: 'task', buildsOn: null, enabled: true, switchable: true, requiredBy: [] },
      { key: 'b', kind: 'task', buildsOn: null, enabled: false, switchable: false, requiredBy: [] },
    ])
  })

  it('drafts a flip and reports the direction', async () => {
    const { result } = await serve(modules([{ key: 'a' }, { key: 'b', enabled: false }]))
    act(() => result.current.setEnabled('a', false))
    act(() => result.current.setEnabled('b', true))
    expect(result.current.isEnabled('a')).toBe(false)
    expect(result.current.isEnabled('b')).toBe(true)
    expect(result.current.enabling && result.current.disabling && result.current.dirty).toBe(true)
  })

  it('flipping back to the stored state is no change', async () => {
    const { result } = await serve(modules([{ key: 'a' }]))
    act(() => result.current.setEnabled('a', false))
    act(() => result.current.setEnabled('a', true))
    expect(result.current.dirty).toBe(false)
  })

  it('sends plain booleans, switching on and off in their own calls', async () => {
    const { result } = await serve(modules([{ key: 'a' }, { key: 'b', enabled: false }]))
    act(() => result.current.setEnabled('a', false))
    act(() => result.current.setEnabled('b', true))
    await act(() => result.current.saveEnabling())
    expect(updateOrganizationModules).toHaveBeenLastCalledWith(sent({ b: true }))
    await act(() => result.current.saveDisabling())
    expect(updateOrganizationModules).toHaveBeenLastCalledWith(sent({ a: false }))
    expect(updateOrganizationModules).toHaveBeenCalledTimes(2)
  })

  it('ignores a flip on a module the organization does not switch', async () => {
    const { result } = await serve(modules([{ key: 'a', switchable: false }]))
    act(() => result.current.setEnabled('a', false))
    expect(result.current.dirty).toBe(false)
  })

  it('drops the flips on reset and sends nothing when nothing changed', async () => {
    const { result } = await serve(modules([{ key: 'a' }]))
    act(() => result.current.setEnabled('a', false))
    act(() => result.current.reset())
    expect(result.current.isEnabled('a')).toBe(true)
    await act(() => result.current.saveDisabling())
    expect(updateOrganizationModules).not.toHaveBeenCalled()
  })

  describe('an inventory and a task on it', () => {
    const stock = (row: Partial<OrganizationModuleResponse> = {}) => ({
      key: 'stock',
      kind: 'inventory' as const,
      ownEnabled: false,
      enabled: true,
      requiredBy: ['chore'],
      ...row,
    })
    const chore = (row: Partial<OrganizationModuleResponse> = {}) => ({
      key: 'chore',
      kind: 'task' as const,
      buildsOn: 'stock',
      ...row,
    })
    const rowOf = (rows: { key: string }[], key: string) => rows.find((row) => row.key === key)

    it('shows the inventory carried by the active task', async () => {
      const { result } = await serve(modules([chore(), stock()]))
      expect(rowOf(result.current.rows, 'stock')).toMatchObject({
        kind: 'inventory',
        enabled: true,
        requiredBy: ['chore'],
      })
      expect(rowOf(result.current.rows, 'chore')).toMatchObject({ buildsOn: 'stock' })
      expect(result.current.isEnabled('stock')).toBe(true)
    })

    it('carries the inventory as soon as the task is switched on', async () => {
      const { result } = await serve(
        modules([
          chore({ enabled: false, ownEnabled: false }),
          stock({ enabled: false, requiredBy: [] }),
        ]),
      )
      act(() => result.current.setEnabled('chore', true))
      expect(rowOf(result.current.rows, 'stock')).toMatchObject({
        enabled: true,
        requiredBy: ['chore'],
      })
      expect(result.current.isEnabled('stock')).toBe(true)
    })

    it('switching a task off reveals the inventory\u2019s own value', async () => {
      const { result } = await serve(modules([chore(), stock()]))
      act(() => result.current.setEnabled('chore', false))
      expect(rowOf(result.current.rows, 'stock')).toMatchObject({ enabled: false, requiredBy: [] })
      expect(result.current.isEnabled('stock')).toBe(false)
    })

    it('a carried inventory cannot be flipped', async () => {
      const { result } = await serve(modules([chore(), stock()]))
      act(() => result.current.setEnabled('stock', true))
      act(() => result.current.setEnabled('stock', false))
      expect(result.current.dirty).toBe(false)
      expect(rowOf(result.current.rows, 'stock')).toMatchObject({ enabled: true })
    })

    it('keeping the inventory sends it', async () => {
      const { result } = await serve(modules([chore(), stock()]))
      act(() => result.current.setEnabled('chore', false))
      act(() => result.current.setEnabled('stock', true))
      expect(rowOf(result.current.rows, 'stock')).toMatchObject({ enabled: true, requiredBy: [] })
      await act(() => result.current.saveEnabling())
      expect(updateOrganizationModules).toHaveBeenLastCalledWith(sent({ stock: true }))
      await act(() => result.current.saveDisabling())
      expect(updateOrganizationModules).toHaveBeenLastCalledWith(sent({ chore: false }))
      expect(updateOrganizationModules).toHaveBeenCalledTimes(2)
    })

    it('compares a flip against the own value, not the shown one', async () => {
      const { result } = await serve(modules([chore(), stock()]))
      act(() => result.current.setEnabled('chore', false))
      act(() => result.current.setEnabled('stock', true))
      act(() => result.current.setEnabled('chore', true))
      expect(result.current.enabling).toBe(true)
      await act(() => result.current.saveEnabling())
      expect(updateOrganizationModules).toHaveBeenLastCalledWith(sent({ stock: true }))
    })

    // The server refuses an own switch-off while an active task carries it.
    it('sends no switch-off for an inventory a task carries again', async () => {
      const { result } = await serve(
        modules([
          chore({ enabled: false, ownEnabled: false }),
          stock({ ownEnabled: true, requiredBy: [] }),
        ]),
      )
      act(() => result.current.setEnabled('stock', false))
      act(() => result.current.setEnabled('chore', true))
      expect(result.current.disabling).toBe(false)
      await act(() => result.current.saveEnabling())
      expect(updateOrganizationModules).toHaveBeenLastCalledWith(sent({ chore: true }))
    })
  })

  it('asks nothing while disabled', () => {
    const { result } = renderHookWithClient(() =>
      useModuleActivationDraft('nord', { enabled: false }),
    )
    expect(getOrganizationModules).not.toHaveBeenCalled()
    expect(result.current.rows).toEqual([])
    expect(result.current.dirty).toBe(false)
  })
})
