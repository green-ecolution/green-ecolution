import { describe, expect, it } from 'vitest'
import { act, renderHook } from '@testing-library/react'
import { usePluginPermissionDraft } from './usePluginPermissionDraft'

describe('usePluginPermissionDraft', () => {
  it('mirrors a plugin permission into the access set while untouched', () => {
    const { result } = renderHook(() => usePluginPermissionDraft())

    act(() => result.current.togglePermission('region:create'))

    expect(result.current.permissions.has('region:create')).toBe(true)
    expect(result.current.accessPermissions.has('region:create')).toBe(true)
    expect(result.current.accessTouched).toBe(false)
  })

  it('touching the access set stops mirroring from then on', () => {
    const { result } = renderHook(() => usePluginPermissionDraft())

    act(() => result.current.toggleAccessPermission('region:read'))
    expect(result.current.accessTouched).toBe(true)

    act(() => result.current.togglePermission('region:create'))

    expect(result.current.permissions.has('region:create')).toBe(true)
    expect(result.current.accessPermissions.has('region:create')).toBe(false)
    expect(result.current.accessPermissions.has('region:read')).toBe(true)
  })

  it('never resets accessTouched on further plugin-permission changes', () => {
    const { result } = renderHook(() => usePluginPermissionDraft())

    act(() => result.current.toggleAccessPermission('region:read'))
    expect(result.current.accessTouched).toBe(true)

    act(() => result.current.togglePermission('region:create'))
    act(() => result.current.togglePermission('region:update'))
    act(() => result.current.togglePermission('region:create')) // toggled back off

    expect(result.current.accessTouched).toBe(true)
  })

  it('reset returns both sets and the touched flag to their initial state', () => {
    const { result } = renderHook(() =>
      usePluginPermissionDraft(['region:create'], ['region:create']),
    )

    act(() => result.current.toggleAccessPermission('region:read'))
    expect(result.current.accessTouched).toBe(true)
    expect(result.current.accessPermissions.has('region:read')).toBe(true)

    act(() => result.current.reset(['region:create'], ['region:create']))

    expect([...result.current.permissions]).toEqual(['region:create'])
    expect([...result.current.accessPermissions]).toEqual(['region:create'])
    expect(result.current.accessTouched).toBe(false)
  })
})
