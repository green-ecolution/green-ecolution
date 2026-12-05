import { describe, expect, it, vi } from 'vitest'
import { act, renderHook } from '@testing-library/react'
import type { Permissions } from '../../../lib/auth/permissions'
import { useRemoveAction } from './useDetailActions'

const navigate = vi.fn(() => Promise.resolve())

vi.mock('@tanstack/react-router', () => ({ useNavigate: () => navigate }))
vi.mock('../../../lib/auth/usePermissions', () => ({
  usePermissions: (): Permissions => new Set(['sensor:delete']),
}))
vi.mock('../../../lib/queryInvalidation', () => ({
  useInvalidateQueryRoots: () => () => Promise.resolve(),
}))
vi.mock('../../../hooks/createToast', () => ({ default: () => vi.fn() }))

describe('useRemoveAction', () => {
  it('is pending while the delete runs', async () => {
    let finish: () => void = () => undefined
    const run = vi.fn(() => new Promise<void>((resolve) => (finish = resolve)))
    const { result } = renderHook(() =>
      useRemoveAction({
        permission: 'sensor:delete',
        run,
        leaveTo: { to: '/dashboard' },
        invalidates: [],
        texts: { menuItem: '', dialogTitle: '', dialogDescription: '', success: '', error: '' },
      }),
    )
    expect(result.current.available).toBe(true)
    expect(result.current.pending).toBe(false)

    let done: Promise<void> = Promise.resolve()
    act(() => {
      done = result.current.confirm()
    })
    expect(result.current.pending).toBe(true)

    await act(async () => {
      finish()
      await done
    })
    expect(result.current.pending).toBe(false)
  })
})
