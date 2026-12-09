import { createFileRoute, useNavigate } from '@tanstack/react-router'
import { Suspense, useCallback, useEffect, useRef, useState } from 'react'
import { FormProvider, type DefaultValues } from 'react-hook-form'
import { useSuspenseQuery } from '@tanstack/react-query'
import { useTranslation } from 'react-i18next'
import { Button } from '@green-ecolution/ui'
import { Trash2 } from 'lucide-react'
import { treeQueries } from '../../../../../../api/queries'
import { treesRoots } from '../../../../../../api/roots'
import { treeApi } from '../../../../../../api/client'
import type { TreeForm } from '../../../../../../schema/treeSchema'
import { useTreeForm } from '../../../../../../hooks/useTreeForm'
import { TREES, treeObject } from '../../../../../../lib/targets'
import { useContributedInvalidations } from '@green-ecolution/module-kit/modules/objectContributions'
import createToast from '@green-ecolution/module-kit/hooks/createToast'
import { useInvalidateQueryRoots } from '@green-ecolution/module-kit/lib/queryInvalidation'
import {
  entityNotFound,
  forbiddenErrorComponent,
  prefetch,
  requirePermission,
} from '@green-ecolution/module-kit/lib/router'
import { useHasPermission } from '@green-ecolution/module-kit/lib/auth/useHasPermission'
import { moduleRoute } from '@green-ecolution/module-kit/modules/moduleRoute'
import FormForTree from '../../../../../../components/form/FormForTree'
import DeleteConfirmDialog from '@green-ecolution/module-kit/components/general/DeleteConfirmDialog'
import UnsavedChangesDialog from '@green-ecolution/module-kit/components/general/form/UnsavedChangesDialog'
import DraggableMarker, {
  type DraggableMarkerLngLat,
} from '@green-ecolution/module-kit/components/map-gl/DraggableMarker'
import MapPanel from '@green-ecolution/module-kit/components/map-gl/MapPanel'
import { useMaplibreMap } from '@green-ecolution/module-kit/components/map-gl/MapContext'
import { isMapAlive } from '@green-ecolution/module-kit/components/map-gl/mapReady'
import ContextTreeLayers from '../../../../../../components/map-gl/layers/ContextTreeLayers'

export const Route = createFileRoute('/_protected/map/trees/edit/$treeId/')({
  ...moduleRoute(TREES, {
    beforeLoad: requirePermission(['tree:update']),
    errorComponent: forbiddenErrorComponent(
      entityNotFound({
        entityName: { key: 'trees:map.entityName' },
        backTo: '/trees',
        backLabel: { key: 'trees:map.backToList' },
      }),
    ),
  }),
  component: EditTreeOnMap,
  loader: ({ context: { queryClient }, params: { treeId } }) => {
    prefetch(queryClient, treeQueries.detail(treeId), 'treeQueries.detail')
  },
})

function EditTreeOnMap() {
  const { t } = useTranslation('trees', { keyPrefix: 'map' })
  const { treeId } = Route.useParams()
  const navigate = useNavigate({ from: Route.fullPath })
  const invalidate = useInvalidateQueryRoots()
  const taskKeys = useContributedInvalidations(treeObject)
  const showToast = createToast()
  const map = useMaplibreMap()
  const { data: tree } = useSuspenseQuery(treeQueries.detail(treeId))
  const [pos, setPos] = useState<DraggableMarkerLngLat>({ lng: tree.longitude, lat: tree.latitude })
  const [confirmDelete, setConfirmDelete] = useState(false)

  const isProvider = !!tree.provider
  const canDelete = useHasPermission(['tree:delete'])

  const initForm: DefaultValues<TreeForm> = {
    latitude: tree.latitude,
    longitude: tree.longitude,
    number: tree.number,
    species: tree.species,
    plantingYear: tree.plantingYear,
    description: tree.description,
    provider: tree.provider ?? undefined,
  }

  const { mutate, isError, error, form, navigationBlocker, saveDraft } = useTreeForm('update', {
    treeId,
    initForm,
  })

  // Frame the tree once when the panel opens; later coordinate edits are driven
  // by the draggable marker, not this fly-to.
  const initialCoord = useRef({ lng: tree.longitude, lat: tree.latitude })
  useEffect(() => {
    if (!isMapAlive(map)) return
    map.flyTo({ center: [initialCoord.current.lng, initialCoord.current.lat], zoom: 18 })
  }, [map])

  const handleDragEnd = useCallback(
    (p: DraggableMarkerLngLat) => {
      setPos(p)
      form.setValue('latitude', p.lat, { shouldValidate: true, shouldDirty: true })
      form.setValue('longitude', p.lng, { shouldValidate: true, shouldDirty: true })
    },
    [form],
  )

  const onSubmit = (data: TreeForm) => mutate(data)

  const handleCancel = () => {
    navigate({ to: '/map', search: (prev) => prev }).catch((error) =>
      console.error('Navigation failed:', error),
    )
  }

  const handleDelete = () => {
    navigationBlocker.allowNavigation()
    treeApi
      .deleteTree({ treeId })
      // Invalidate only after leaving: this panel holds a live query on the
      // tree, which would refetch into a 404 while still mounted.
      .then(() => navigate({ to: '/map', search: (prev) => prev }))
      .then(() => invalidate([...treesRoots.tree, ...taskKeys]))
      .then(() => showToast(t('deleteSuccess')))
      .catch((error) => {
        console.error('Delete failed:', error)
        showToast(t('deleteError'), 'error')
      })
  }

  return (
    <>
      <Suspense fallback={null}>
        <ContextTreeLayers />
      </Suspense>

      {!isProvider && <DraggableMarker lng={pos.lng} lat={pos.lat} onDragEnd={handleDragEnd} />}

      <MapPanel title={t('editTitle')} onClose={handleCancel}>
        {!isProvider && (
          <p className="mb-5 shrink-0 text-sm text-dark-600">{t('dragMarkerHint')}</p>
        )}
        <FormProvider {...form}>
          <FormForTree
            isReadonly={isProvider}
            displayError={isError}
            errorMessage={error?.message}
            onSubmit={onSubmit}
            onBlur={saveDraft}
            hideLocation
            fullWidth
          />
        </FormProvider>
        {!isProvider && canDelete && (
          <Button
            type="button"
            variant="ghost"
            onClick={() => setConfirmDelete(true)}
            className="mt-3 shrink-0 self-start text-destructive hover:text-destructive"
          >
            <Trash2 className="size-4" />
            {t('deleteButton')}
          </Button>
        )}
      </MapPanel>

      <DeleteConfirmDialog
        open={confirmDelete}
        onOpenChange={setConfirmDelete}
        title={t('deleteConfirmTitle')}
        description={t('deleteConfirmDescription')}
        onConfirm={handleDelete}
      />

      <UnsavedChangesDialog blocker={navigationBlocker} />
    </>
  )
}
