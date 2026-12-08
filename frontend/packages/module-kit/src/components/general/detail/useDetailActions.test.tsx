import type { ReactElement } from 'react'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { act, renderHook, waitFor } from '@testing-library/react'
import { ResponseError } from '@green-ecolution/backend-client'
import type { Permissions } from '../../../lib/auth/permissions'
import { switchLanguage } from '../../../lib/i18n/instance'
import { useRemoveAction, useTransferAction, type TransferConfig } from './useDetailActions'

const navigate = vi.fn(() => Promise.resolve())
const toast = vi.fn()

vi.mock('@tanstack/react-router', () => ({ useNavigate: () => navigate }))
vi.mock('../../../lib/auth/usePermissions', () => ({
  usePermissions: (): Permissions => new Set(['sensor:delete', 'sensor:update']),
}))
vi.mock('../../../lib/queryInvalidation', () => ({
  useInvalidateQueryRoots: () => () => Promise.resolve(),
}))
vi.mock('../../../hooks/createToast', () => ({ default: () => toast }))
vi.mock('../transfer/useTransferTargets', () => ({
  useTransferTargets: () => [{ id: 'target', name: 'Ziel' }],
}))

beforeEach(async () => {
  toast.mockClear()
  await switchLanguage('de')
})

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

describe('useTransferAction', () => {
  const failingWith = (status: number, body: unknown): TransferConfig => ({
    permission: 'sensor:update',
    organizationId: 'source',
    run: () =>
      Promise.reject(
        new ResponseError(
          new Response(JSON.stringify(body), {
            status,
            headers: { 'content-type': 'application/json' },
          }),
        ),
      ),
    invalidates: [],
    texts: {
      dialogTitle: '',
      dialogDescription: '',
      success: '',
      error: 'Verschieben fehlgeschlagen',
    },
  })

  const confirmTransfer = (transfer: TransferConfig) => {
    vi.spyOn(console, 'error').mockImplementation(() => undefined)
    const { result } = renderHook(() => useTransferAction(transfer))
    const dialog = result.current.dialog as ReactElement<{ onConfirm: (id: string) => void }>
    act(() => dialog.props.onConfirm('target'))
  }

  it('says why the backend refused the move', async () => {
    confirmTransfer(
      failingWith(422, { error: 'mismatch', code: 'organization_mismatch.role_vs_user' }),
    )

    await waitFor(() =>
      expect(toast).toHaveBeenCalledWith(
        'Die Rolle gehört zu einer anderen Organisation als die ausgewählte Person.',
        'error',
      ),
    )
  })

  it('keeps its own error text when the response names no cause', async () => {
    confirmTransfer(failingWith(500, { error: 'boom' }))

    await waitFor(() => expect(toast).toHaveBeenCalledWith('Verschieben fehlgeschlagen', 'error'))
  })
})
