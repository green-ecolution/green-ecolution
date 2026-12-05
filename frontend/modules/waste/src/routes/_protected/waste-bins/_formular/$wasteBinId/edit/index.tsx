import { createFileRoute, getRouteApi } from '@tanstack/react-router'
import { useTranslation } from 'react-i18next'
import type { WasteBinForm } from '../../../../../../lib/drafts'
import EntityFormPage from '@green-ecolution/module-kit/components/general/form/EntityFormPage'
import { useInitFormQuery } from '@green-ecolution/module-kit/hooks/form/useInitForm'
import { pendingLoading } from '@green-ecolution/module-kit/lib/router'
import { wasteBinQueries } from '../../../../../../api/queries'
import type { WasteBin } from '../../../../../../api/client'
import FormForWasteBin from '../../../../../../components/FormForWasteBin'
import { useWasteBinForm } from '../../../../../../hooks/useWasteBinForm'

const wasteBinFormRoute = getRouteApi('/_protected/waste-bins/_formular/$wasteBinId')

export const Route = createFileRoute('/_protected/waste-bins/_formular/$wasteBinId/edit/')({
  component: EditWasteBin,
  pendingComponent: pendingLoading({ key: 'waste:detail.loadingLabel' }),
})

function EditWasteBin() {
  const { t } = useTranslation('waste')
  const { wasteBinId } = wasteBinFormRoute.useParams()
  const { initForm, loadedData } = useInitFormQuery<WasteBin, WasteBinForm>(
    wasteBinQueries.detail(wasteBinId),
    (bin) => ({
      number: bin.number,
      latitude: bin.latitude,
      longitude: bin.longitude,
      volumeLiters: bin.volumeLiters,
      depthCm: bin.depthCm,
    }),
  )
  const { mutate, isError, error, form, navigationBlocker, saveDraft } = useWasteBinForm('update', {
    wasteBinId,
    initForm,
  })

  const onSubmit = (data: WasteBinForm) => mutate(data)

  return (
    <EntityFormPage
      backLink={{
        link: { to: '/waste-bins/$wasteBinId', params: { wasteBinId } },
        label: t('update.backLabel'),
      }}
      title={t('update.title', { number: loadedData.number })}
      description={t('update.description')}
      form={form}
      navigationBlocker={navigationBlocker}
    >
      <FormForWasteBin
        displayError={isError}
        errorMessage={error?.message}
        onSubmit={onSubmit}
        onBlur={saveDraft}
      />
    </EntityFormPage>
  )
}
