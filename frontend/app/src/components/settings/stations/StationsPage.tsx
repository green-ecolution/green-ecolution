import { useState } from 'react'
import { useQuery } from '@tanstack/react-query'
import { useTranslation } from 'react-i18next'
import { MapPin, Plus } from 'lucide-react'
import { Button, Loading } from '@green-ecolution/ui'
import type { StartPointResponse } from '@green-ecolution/module-kit/api/backendApi'
import { routingStartPointsQuery, userQueries } from '@green-ecolution/module-kit/api/queries'
import { useStationMutations } from '@/hooks/useStationMutations'
import {
  buildTree,
  flatten,
} from '@green-ecolution/module-kit/components/settings/organization/organizationTree'
import { useSettingsOrganization } from '../organization/useSettingsOrganization'
import StationDialog, { type StationPayload } from './StationDialog'
import StationList from './StationList'

type DialogState = { mode: 'create' } | { mode: 'edit'; station: StartPointResponse } | null

const StationsPage = () => {
  const { t } = useTranslation('settings')
  const { orgId, organizations, can } = useSettingsOrganization()
  const { data: allStations, isPending } = useQuery(routingStartPointsQuery())
  const { data: mapView } = useQuery(userQueries.mapView())
  const { create, update, remove, setDefault, transfer } = useStationMutations()
  const [dialog, setDialog] = useState<DialogState>(null)

  const subtree = buildTree(organizations, orgId)
  const listedOrgIds = new Set(subtree ? flatten(subtree).map((org) => org.id) : [orgId])
  // null means routing is switched off, which is not the same as an empty list.
  const stations = allStations?.filter((station) => listedOrgIds.has(station.organizationId))

  const handleSubmit = (payload: StationPayload) => {
    const onSuccess = () => setDialog(null)
    if (dialog?.mode === 'edit') {
      update.mutate({ id: dialog.station.id, body: payload }, { onSuccess })
      return
    }
    create.mutate(payload, { onSuccess })
  }

  return (
    <div className="flex flex-col gap-8">
      <div className="flex flex-col gap-4 sm:flex-row sm:items-start sm:justify-between">
        <article className="flex-1">
          <h2 className="font-lato text-xl font-bold">{t('stations.title')}</h2>
          <p className="mt-2 max-w-prose text-sm text-dark-600">{t('stations.intro')}</p>
        </article>
        {allStations && can(['start_point:create']) && (
          <Button
            type="button"
            size="sm"
            className="w-full sm:w-auto sm:shrink-0"
            onClick={() => setDialog({ mode: 'create' })}
          >
            <Plus className="size-4" aria-hidden />
            {t('stations.createButton')}
          </Button>
        )}
      </div>

      {isPending ? (
        <Loading className="mt-10 justify-center" label={t('stations.loading')} />
      ) : allStations === null || allStations === undefined ? (
        <div className="rounded-xl border border-dashed border-dark-200 bg-white p-8 text-center">
          <MapPin className="mx-auto size-8 text-dark-400" aria-hidden />
          <p className="mx-auto mt-4 max-w-prose text-sm text-dark-600">
            {t('stations.routingDisabled')}
          </p>
        </div>
      ) : (
        <StationList
          stations={stations ?? []}
          organizations={organizations}
          onEdit={(station) => setDialog({ mode: 'edit', station })}
          onSetDefault={(station) => setDefault.mutate(station.id)}
          onDelete={(station) => remove.mutate(station.id)}
          onTransfer={(station, organizationId) =>
            transfer.mutate({ id: station.id, organizationId })
          }
        />
      )}

      <StationDialog
        open={dialog !== null}
        mode={dialog?.mode ?? 'create'}
        station={dialog?.mode === 'edit' ? dialog.station : undefined}
        organizationId={orgId}
        initialPosition={mapView && { lat: mapView.center[0], lng: mapView.center[1] }}
        saving={create.isPending || update.isPending}
        onOpenChange={(open) => {
          if (!open) setDialog(null)
        }}
        onSubmit={handleSubmit}
      />
    </div>
  )
}

export default StationsPage
