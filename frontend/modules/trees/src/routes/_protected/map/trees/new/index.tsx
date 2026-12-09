import { createFileRoute, useNavigate } from '@tanstack/react-router'
import { Suspense, useEffect, useState } from 'react'
import { FormProvider } from 'react-hook-form'
import { MapPin } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { useTreeForm } from '../../../../../hooks/useTreeForm'
import type { TreeForm } from '../../../../../schema/treeSchema'
import FormForTree from '../../../../../components/form/FormForTree'
import UnsavedChangesDialog from '@green-ecolution/module-kit/components/general/form/UnsavedChangesDialog'
import MapPlacement, {
  type LngLat,
} from '@green-ecolution/module-kit/components/map-gl/MapPlacement'
import MapPanel from '@green-ecolution/module-kit/components/map-gl/MapPanel'
import ContextTreeLayers from '../../../../../components/map-gl/layers/ContextTreeLayers'

export const Route = createFileRoute('/_protected/map/trees/new/')({
  component: NewTree,
})

const defaultForm = () => ({
  plantingYear: new Date().getFullYear(),
})

function NewTree() {
  const { t } = useTranslation('trees', { keyPrefix: 'map' })
  const navigate = useNavigate({ from: Route.fullPath })
  const [pos, setPos] = useState<LngLat>()

  const { mutate, isError, error, form, navigationBlocker, saveDraft } = useTreeForm('create', {
    initForm: defaultForm(),
  })

  useEffect(() => {
    if (!pos) return
    form.setValue('latitude', pos.lat, { shouldValidate: true, shouldDirty: true })
    form.setValue('longitude', pos.lng, { shouldValidate: true, shouldDirty: true })
  }, [pos, form])

  const onSubmit = (data: TreeForm) => mutate(data)

  const handleCancel = () => {
    navigate({ to: '/map', search: (prev) => prev }).catch((error) =>
      console.error('Navigation failed:', error),
    )
  }

  return (
    <>
      <Suspense fallback={null}>
        <ContextTreeLayers />
      </Suspense>

      <MapPanel title={t('newTitle')} onClose={handleCancel} mobileCollapsedSnap="260px">
        {pos ? (
          <>
            <div className="mb-5 flex shrink-0 items-center gap-3 rounded-lg bg-dark-50 px-3 py-2.5">
              <span className="flex size-7 shrink-0 items-center justify-center rounded-full bg-white text-primary-500 shadow-sm">
                <MapPin className="size-4" />
              </span>
              <div className="min-w-0">
                <p className="text-sm font-medium text-dark-800">{t('locationSelected')}</p>
                <p className="truncate text-xs tabular-nums text-dark-400">
                  {pos.lat.toFixed(5)}, {pos.lng.toFixed(5)}
                </p>
              </div>
            </div>
            <FormProvider {...form}>
              <FormForTree
                isReadonly={false}
                displayError={isError}
                errorMessage={error?.message}
                onSubmit={onSubmit}
                onBlur={saveDraft}
                hideLocation
                fullWidth
              />
            </FormProvider>
          </>
        ) : (
          <p className="text-dark-600">{t('clickToSetLocationHint')}</p>
        )}
      </MapPanel>

      <MapPlacement position={pos} onChange={setPos} />

      <UnsavedChangesDialog blocker={navigationBlocker} />
    </>
  )
}
