import { useTranslation } from 'react-i18next'
import { EmptyState } from '@green-ecolution/ui'

/** For callers who may do none of the open steps: setup is someone else's job. */
const SetupPending = () => {
  const { t } = useTranslation('dashboard')
  return <EmptyState title={t('setup.pending.title')} description={t('setup.pending.text')} />
}

export default SetupPending
