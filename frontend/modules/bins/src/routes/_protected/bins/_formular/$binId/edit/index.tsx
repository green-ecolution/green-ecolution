import { createFileRoute, getRouteApi } from '@tanstack/react-router'
import { useTranslation } from 'react-i18next'
import type { BinForm } from '../../../../../../lib/drafts'
import EntityFormPage from '@green-ecolution/module-kit/components/general/form/EntityFormPage'
import { useInitFormQuery } from '@green-ecolution/module-kit/hooks/form/useInitForm'
import { pendingLoading } from '@green-ecolution/module-kit/lib/router'
import { binQueries } from '../../../../../../api/queries'
import type { Bin } from '../../../../../../api/client'
import FormForBin from '../../../../../../components/FormForBin'
import { useBinForm } from '../../../../../../hooks/useBinForm'

const binFormRoute = getRouteApi('/_protected/bins/_formular/$binId')

export const Route = createFileRoute('/_protected/bins/_formular/$binId/edit/')({
  component: EditBin,
  pendingComponent: pendingLoading({ key: 'bins:detail.loadingLabel' }),
})

function EditBin() {
  const { t } = useTranslation('bins')
  const { binId } = binFormRoute.useParams()
  const { initForm, loadedData } = useInitFormQuery<Bin, BinForm>(
    binQueries.detail(binId),
    (bin) => ({
      number: bin.number,
      latitude: bin.latitude,
      longitude: bin.longitude,
      volumeLiters: bin.volumeLiters,
      depthCm: bin.depthCm,
    }),
  )
  const { mutate, isError, error, form, navigationBlocker, saveDraft } = useBinForm('update', {
    binId,
    initForm,
  })

  const onSubmit = (data: BinForm) => mutate(data)

  return (
    <EntityFormPage
      backLink={{
        link: { to: '/bins/$binId', params: { binId } },
        label: t('update.backLabel'),
      }}
      title={t('update.title', { number: loadedData.number })}
      description={t('update.description')}
      form={form}
      navigationBlocker={navigationBlocker}
    >
      <FormForBin
        displayError={isError}
        errorMessage={error?.message}
        onSubmit={onSubmit}
        onBlur={saveDraft}
      />
    </EntityFormPage>
  )
}
