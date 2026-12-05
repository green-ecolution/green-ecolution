import { useState, type ReactNode } from 'react'
import { Link, type LinkOptions } from '@tanstack/react-router'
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
import { satisfies, type Permission } from '../../../lib/auth/permissions'
import { usePermissions } from '../../../lib/auth/usePermissions'
import DeleteConfirmDialog from '../DeleteConfirmDialog'
import {
  useRemoveAction,
  useTransferAction,
  type RemoveConfig,
  type TransferConfig,
} from './useDetailActions'

interface EntityDetailActionsProps {
  edit?: { link: LinkOptions; label: string; permission: Permission }
  transfer?: TransferConfig
  remove?: RemoveConfig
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
  const permissions = usePermissions()
  const [confirmDelete, setConfirmDelete] = useState(false)
  const transferAction = useTransferAction(transfer)
  const removeAction = useRemoveAction(remove)

  const canEdit = edit !== undefined && satisfies(permissions, [edit.permission])
  const canDelete = removeAction.available
  const canTransfer = transferAction.available
  const hasMenu = canDelete || canTransfer || extraItems !== undefined

  if (!canEdit && !hasMenu) return null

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
                    transfer?.blockedReason ? 'items-start gap-2 px-3 py-2' : 'gap-2 px-3 py-2'
                  }
                  disabled={transferAction.blocked}
                  onSelect={transferAction.open}
                >
                  <ArrowRightLeft className={transfer?.blockedReason ? 'mt-0.5' : undefined} />
                  {transfer?.blockedReason ? (
                    <span className="flex flex-col gap-0.5">
                      {t('transfer.menuItem')}
                      <span className="text-xs text-muted-foreground">
                        {transfer?.blockedReason}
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
                  {remove?.texts.menuItem}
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
          title={remove?.texts.dialogTitle ?? ''}
          description={remove?.texts.dialogDescription ?? ''}
          onConfirm={() => void removeAction.confirm()}
        />
      )}
      {transferAction.dialog}
    </>
  )
}

export default EntityDetailActions
