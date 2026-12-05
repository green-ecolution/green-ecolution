import { useState, type ReactNode } from 'react'
import { Link, useNavigate, type LinkOptions } from '@tanstack/react-router'
import type { QueryKey } from '@tanstack/react-query'
import { ArrowRightLeft, ChevronDown, Pencil, Trash2 } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import {
  Button,
  ButtonGroup,
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from '@green-ecolution/ui'
import createToast from '../../../hooks/createToast'
import { satisfies, type Permission } from '../../../lib/auth/permissions'
import { usePermissions } from '../../../lib/auth/usePermissions'
import { useInvalidateQueryRoots } from '../../../lib/queryInvalidation'
import DeleteConfirmDialog from '../DeleteConfirmDialog'
import TransferOrganizationDialog from '../transfer/TransferOrganizationDialog'
import { useTransferTargets } from '../transfer/useTransferTargets'

interface EntityDetailActionsProps {
  edit?: { link: LinkOptions; label: string; permission: Permission }
  transfer?: {
    permission: Permission
    organizationId: string
    run: (organizationId: string) => Promise<unknown>
    invalidates: readonly QueryKey[]
    /** Disables the menu item and is shown below it. */
    blockedReason?: string
    texts: { dialogTitle: string; dialogDescription: string; success: string; error: string }
  }
  remove?: {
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
  /** Rendered first in the menu, before transfer and delete. */
  extraItems?: ReactNode
  moreActionsLabel?: string
}

const EntityDetailActions = ({
  edit,
  transfer,
  remove,
  extraItems,
  moreActionsLabel,
}: EntityDetailActionsProps) => {
  const { t } = useTranslation('common')
  const navigate = useNavigate()
  const invalidate = useInvalidateQueryRoots()
  const showToast = createToast()
  const permissions = usePermissions()
  const [confirmDelete, setConfirmDelete] = useState(false)
  const [transferOpen, setTransferOpen] = useState(false)
  const [transferPending, setTransferPending] = useState(false)
  // Hooks cannot be conditional, so a missing transfer asks about a harmless right.
  const transferTargets = useTransferTargets(
    transfer?.permission ?? 'organization:read',
    transfer?.organizationId ?? '',
  )

  const canEdit = edit !== undefined && satisfies(permissions, [edit.permission])
  const canDelete = remove !== undefined && satisfies(permissions, [remove.permission])
  const canTransfer =
    transfer !== undefined &&
    satisfies(permissions, [transfer.permission]) &&
    transferTargets.length > 0
  const hasMenu = canDelete || canTransfer || extraItems !== undefined

  if (!canEdit && !hasMenu) return null

  const handleTransfer = (organizationId: string) => {
    if (!transfer) return
    setTransferPending(true)
    transfer
      .run(organizationId)
      .then(async () => {
        setTransferOpen(false)
        showToast(transfer.texts.success)
        await invalidate(transfer.invalidates, { reloadRoutes: true })
      })
      .catch((error) => {
        console.error('Transfer failed:', error)
        showToast(transfer.texts.error, 'error')
      })
      .finally(() => setTransferPending(false))
  }

  const handleDelete = () => {
    if (!remove) return
    remove
      .run()
      // Invalidate only after leaving: the page holds a live query on the
      // entity, which would refetch into a 404 while still mounted.
      .then(() => navigate(remove.leaveTo))
      .then(() => invalidate(remove.invalidates))
      .then(() => showToast(remove.texts.success))
      .catch((error) => {
        console.error('Delete failed:', error)
        showToast(remove.texts.error, 'error')
      })
  }

  return (
    <>
      <ButtonGroup>
        {canEdit && (
          <Button variant="outline" asChild>
            <Link {...edit.link}>
              {edit.label}
              <Pencil className="stroke-1" />
            </Link>
          </Button>
        )}
        {hasMenu && (
          <DropdownMenu>
            <DropdownMenuTrigger asChild>
              <Button
                variant="outline"
                size="icon"
                aria-label={moreActionsLabel ?? t('detail.moreActions')}
                className="[&_svg]:size-4 [&_svg]:transition-transform [&_svg]:duration-base data-[state=open]:[&_svg]:rotate-180 motion-reduce:[&_svg]:transition-none"
              >
                <ChevronDown />
              </Button>
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end" className="min-w-[12rem]">
              {extraItems}
              {canTransfer && (
                <DropdownMenuItem
                  className={
                    transfer.blockedReason ? 'items-start gap-2 px-3 py-2' : 'gap-2 px-3 py-2'
                  }
                  disabled={transfer.blockedReason !== undefined}
                  onSelect={() => setTransferOpen(true)}
                >
                  <ArrowRightLeft className={transfer.blockedReason ? 'mt-0.5' : undefined} />
                  {transfer.blockedReason ? (
                    <span className="flex flex-col gap-0.5">
                      {t('transfer.menuItem')}
                      <span className="text-xs text-muted-foreground">
                        {transfer.blockedReason}
                      </span>
                    </span>
                  ) : (
                    t('transfer.menuItem')
                  )}
                </DropdownMenuItem>
              )}
              {canDelete && (
                <DropdownMenuItem
                  className="gap-2 px-3 py-2 text-destructive focus:bg-destructive/10 focus:text-destructive"
                  onSelect={() => setConfirmDelete(true)}
                >
                  <Trash2 />
                  {remove.texts.menuItem}
                </DropdownMenuItem>
              )}
            </DropdownMenuContent>
          </DropdownMenu>
        )}
      </ButtonGroup>
      {canDelete && (
        <DeleteConfirmDialog
          open={confirmDelete}
          onOpenChange={setConfirmDelete}
          title={remove.texts.dialogTitle}
          description={remove.texts.dialogDescription}
          onConfirm={handleDelete}
        />
      )}
      {canTransfer && (
        <TransferOrganizationDialog
          open={transferOpen}
          onOpenChange={setTransferOpen}
          title={transfer.texts.dialogTitle}
          description={transfer.texts.dialogDescription}
          organizations={transferTargets}
          pending={transferPending}
          onConfirm={handleTransfer}
        />
      )}
    </>
  )
}

export default EntityDetailActions
