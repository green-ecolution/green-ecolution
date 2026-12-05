import { queryRoots } from '@green-ecolution/module-kit/api/queries'
import { useState } from 'react'
import { useTranslation } from 'react-i18next'
import { ArrowRightLeft, ChevronDown, Link2, Link2Off, Replace, Trash2 } from 'lucide-react'
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogIcon,
  AlertDialogTitle,
  Button,
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from '@green-ecolution/ui'
import type { Sensor } from '@green-ecolution/module-kit/api/backendApi'
import { sensorApi } from '@green-ecolution/module-kit/api/backendApi'
import {
  useRemoveAction,
  useTransferAction,
} from '@green-ecolution/module-kit/components/general/detail/useDetailActions'
import { useHasPermission } from '@green-ecolution/module-kit/lib/auth/useHasPermission'
import { targetTextKey } from '@green-ecolution/module-kit/lib/targets'
import { useSensorActions } from './SensorActionsContext'

interface SensorActionsMenuProps {
  sensor: Sensor
}

const SensorActionsMenu = ({ sensor }: SensorActionsMenuProps) => {
  const { t, i18n } = useTranslation(['sensor', 'common'])
  const sensorId = sensor.id
  const actions = useSensorActions()
  const isPrepared = sensor.status === 'prepared'
  const [dialogOpen, setDialogOpen] = useState(false)
  const canUpdate = useHasPermission(['sensor:update'])
  const canDelete = useHasPermission(['sensor:delete'])
  // A bound sensor moves with its target, the backend refuses it alone.
  const transferBlocked = sensor.target != null
  const transfer = useTransferAction({
    permission: 'sensor:update',
    organizationId: sensor.organizationId,
    run: (organizationId) =>
      sensorApi.transferSensor({ sensorId, transferRequest: { organizationId } }),
    invalidates: queryRoots.sensor,
    blockedReason: transferBlocked ? t('actions.transferBlockedBound') : undefined,
    texts: {
      dialogTitle: t('actions.transferDialogTitle', { id: sensorId }),
      dialogDescription: t('actions.transferDialogDescription'),
      success: t('actions.transferSuccessToast'),
      error: t('actions.transferFailedToast'),
    },
  })
  const remove = useRemoveAction({
    permission: 'sensor:delete',
    run: () => sensorApi.deleteSensor({ sensorId }),
    leaveTo: { to: '/sensors', search: { page: 1 } },
    // The target's module too, because deleting a sensor detaches it from its target.
    invalidates: [...queryRoots.sensor, ...(actions.currentTarget?.invalidate ?? [])],
    texts: {
      menuItem: t('actions.deleteSensor'),
      dialogTitle: t('actions.deleteConfirmTitle'),
      dialogDescription: t('actions.deleteConfirmDescription', { id: sensorId }),
      success: t('actions.deleteSuccessToast'),
      error: t('actions.deleteFailedToast'),
    },
  })

  if (!canUpdate && !canDelete) return null

  return (
    <AlertDialog open={dialogOpen} onOpenChange={setDialogOpen}>
      <DropdownMenu>
        <DropdownMenuTrigger asChild>
          <Button variant="outline" size="sm" className="gap-2 [&_svg]:size-4">
            {t('actions.menuButton')}
            <ChevronDown />
          </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end" className="min-w-56">
          {canUpdate && actions.canAssign && isPrepared && (
            <DropdownMenuItem className="cursor-pointer" onSelect={() => actions.requestActivate()}>
              <Link2 className="mr-2 size-4" />
              {i18n.t(
                targetTextKey(
                  actions.textTarget,
                  'activateAction',
                  'sensor:actions.activateAssign',
                ),
              )}
            </DropdownMenuItem>
          )}
          {canUpdate && actions.canAssign && !isPrepared && (
            <DropdownMenuItem className="cursor-pointer" onSelect={() => actions.requestReassign()}>
              <Replace className="mr-2 size-4" />
              {i18n.t(
                targetTextKey(actions.textTarget, 'reassignAction', 'sensor:actions.reassign'),
              )}
            </DropdownMenuItem>
          )}
          {canUpdate && !isPrepared && (
            <DropdownMenuItem className="cursor-pointer" onSelect={() => actions.requestRemove()}>
              <Link2Off className="mr-2 size-4" />
              {i18n.t(
                targetTextKey(actions.textTarget, 'removeLinkAction', 'sensor:actions.removeLink'),
              )}
            </DropdownMenuItem>
          )}
          {transfer.available && (
            <DropdownMenuItem
              className="cursor-pointer items-start"
              disabled={transfer.blocked}
              onSelect={transfer.open}
            >
              <ArrowRightLeft className="mr-2 mt-0.5 size-4" />
              <span className="flex flex-col gap-0.5">
                {t('common:transfer.menuItem')}
                {transferBlocked && (
                  <span className="text-xs text-muted-foreground">
                    {t('actions.transferBlockedBound')}
                  </span>
                )}
              </span>
            </DropdownMenuItem>
          )}
          {canDelete && (
            <DropdownMenuItem
              className="text-destructive focus:text-destructive cursor-pointer"
              onSelect={(e) => {
                e.preventDefault()
                setDialogOpen(true)
              }}
            >
              <Trash2 className="mr-2 size-4" />
              {t('actions.deleteSensor')}
            </DropdownMenuItem>
          )}
        </DropdownMenuContent>
      </DropdownMenu>

      {transfer.dialog}

      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogIcon variant="destructive">
            <Trash2 />
          </AlertDialogIcon>
          <AlertDialogTitle>{t('actions.deleteConfirmTitle')}</AlertDialogTitle>
          <AlertDialogDescription>
            {t('actions.deleteConfirmDescription', { id: sensorId })}
          </AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel disabled={remove.pending}>
            {t('common:actions.cancel')}
          </AlertDialogCancel>
          <AlertDialogAction
            disabled={remove.pending}
            onClick={(e) => {
              e.preventDefault()
              void remove.confirm()
            }}
          >
            {remove.pending ? t('actions.deletePending') : t('actions.deleteFinal')}
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  )
}

export default SensorActionsMenu
