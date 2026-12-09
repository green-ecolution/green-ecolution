import { useState, type ReactNode } from 'react'
import { useNavigate, type LinkOptions } from '@tanstack/react-router'
import type { QueryKey } from '@tanstack/react-query'
import createToast from '../../../hooks/createToast'
import { resolveApiError } from '../../../lib/apiError'
import { satisfies, type Permission } from '../../../lib/auth/permissions'
import { usePermissions } from '../../../lib/auth/usePermissions'
import { useInvalidateQueryRoots } from '../../../lib/queryInvalidation'
import TransferOrganizationDialog from '../transfer/TransferOrganizationDialog'
import { useTransferTargets } from '../transfer/useTransferTargets'

export interface TransferConfig {
  permission: Permission
  organizationId: string
  run: (organizationId: string) => Promise<unknown>
  invalidates: readonly QueryKey[]
  /** Disables the menu item and is shown below it. */
  blockedReason?: string
  texts: { dialogTitle: string; dialogDescription: string; success: string; error: string }
}

export interface RemoveConfig {
  permission: Permission
  run: () => Promise<unknown>
  leaveTo: LinkOptions
  invalidates: readonly QueryKey[]
  texts: {
    menuItem: string
    dialogTitle: string
    dialogDescription: string
    success: string
    error: string
  }
}

export const useTransferAction = (transfer: TransferConfig | undefined) => {
  const invalidate = useInvalidateQueryRoots()
  const showToast = createToast()
  const permissions = usePermissions()
  const [open, setOpen] = useState(false)
  const [pending, setPending] = useState(false)
  // Hooks cannot be conditional, so a missing transfer asks about a harmless right.
  const targets = useTransferTargets(
    transfer?.permission ?? 'organization:read',
    transfer?.organizationId ?? '',
  )
  const available =
    transfer !== undefined && satisfies(permissions, [transfer.permission]) && targets.length > 0

  const handleTransfer = (organizationId: string) => {
    if (!transfer) return
    setPending(true)
    transfer
      .run(organizationId)
      .then(async () => {
        setOpen(false)
        showToast(transfer.texts.success)
        await invalidate(transfer.invalidates, { reloadRoutes: true })
      })
      .catch(async (error: unknown) => {
        console.error('Transfer failed:', error)
        // A refusal names its cause, e.g. a task that still holds the object; say that instead.
        const { message, messageKey } = await resolveApiError(error)
        showToast(messageKey.startsWith('code.') ? message : transfer.texts.error, 'error')
      })
      .finally(() => setPending(false))
  }

  const dialog: ReactNode =
    available && transfer ? (
      <TransferOrganizationDialog
        open={open}
        onOpenChange={setOpen}
        title={transfer.texts.dialogTitle}
        description={transfer.texts.dialogDescription}
        organizations={targets}
        pending={pending}
        onConfirm={handleTransfer}
      />
    ) : null

  return {
    available,
    blocked: available && transfer?.blockedReason !== undefined,
    open: () => setOpen(true),
    dialog,
  }
}

export const useRemoveAction = (remove: RemoveConfig | undefined) => {
  const navigate = useNavigate()
  const invalidate = useInvalidateQueryRoots()
  const showToast = createToast()
  const permissions = usePermissions()
  const [pending, setPending] = useState(false)
  const available = remove !== undefined && satisfies(permissions, [remove.permission])

  const confirm = async () => {
    if (!remove) return
    setPending(true)
    try {
      await remove.run()
      // Invalidate only after leaving: the page holds a live query on the
      // entity, which would refetch into a 404 while still mounted.
      await navigate(remove.leaveTo)
      await invalidate(remove.invalidates)
      showToast(remove.texts.success)
    } catch (error) {
      console.error('Delete failed:', error)
      showToast(remove.texts.error, 'error')
    } finally {
      setPending(false)
    }
  }

  return { available, pending, confirm }
}
