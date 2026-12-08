import { createFileRoute } from '@tanstack/react-router'
import { useTranslation } from 'react-i18next'
import type { BinForm } from '../../../../../lib/drafts'
import EntityFormPage from '@green-ecolution/module-kit/components/general/form/EntityFormPage'
import FormForBin from '../../../../../components/FormForBin'
import { useOrganizationChoice } from '@green-ecolution/module-kit/lib/auth/useOrganizationChoice'
import { NEW_BIN_DEFAULTS, useBinForm } from '../../../../../hooks/useBinForm'

export const Route = createFileRoute('/_protected/bins/_formular/new/')({
  component: NewBin,
})

function NewBin() {
  const { t } = useTranslation('bins')
  const { mutate, isError, error, form, navigationBlocker, saveDraft } = useBinForm('create', {
    initForm: NEW_BIN_DEFAULTS,
  })
  const organizations = useOrganizationChoice(form, 'waste_bin:create')

  const onSubmit = (data: BinForm) => mutate(data)

  return (
    <EntityFormPage
      backLink={{ link: { to: '/bins' }, label: t('create.backLabel') }}
      title={t('create.title')}
      description={t('create.description')}
      form={form}
      navigationBlocker={navigationBlocker}
    >
      <FormForBin
        organizations={organizations}
        displayError={isError}
        errorMessage={error?.message}
        onSubmit={onSubmit}
        onBlur={saveDraft}
      />
    </EntityFormPage>
  )
}
