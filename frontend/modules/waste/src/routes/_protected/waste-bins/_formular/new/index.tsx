import { createFileRoute } from '@tanstack/react-router'
import { useTranslation } from 'react-i18next'
import type { WasteBinForm } from '../../../../../lib/drafts'
import EntityFormPage from '@green-ecolution/module-kit/components/general/form/EntityFormPage'
import FormForWasteBin from '../../../../../components/FormForWasteBin'
import { useOrganizationChoice } from '@green-ecolution/module-kit/lib/auth/useOrganizationChoice'
import { NEW_WASTE_BIN_DEFAULTS, useWasteBinForm } from '../../../../../hooks/useWasteBinForm'

export const Route = createFileRoute('/_protected/waste-bins/_formular/new/')({
  component: NewWasteBin,
})

function NewWasteBin() {
  const { t } = useTranslation('waste')
  const { mutate, isError, error, form, navigationBlocker, saveDraft } = useWasteBinForm('create', {
    initForm: NEW_WASTE_BIN_DEFAULTS,
  })
  const organizations = useOrganizationChoice(form, 'waste_bin:create')

  const onSubmit = (data: WasteBinForm) => mutate(data)

  return (
    <EntityFormPage
      backLink={{ link: { to: '/waste-bins' }, label: t('create.backLabel') }}
      title={t('create.title')}
      description={t('create.description')}
      form={form}
      navigationBlocker={navigationBlocker}
    >
      <FormForWasteBin
        organizations={organizations}
        displayError={isError}
        errorMessage={error?.message}
        onSubmit={onSubmit}
        onBlur={saveDraft}
      />
    </EntityFormPage>
  )
}
