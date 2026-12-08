import { Link } from '@tanstack/react-router'
import { useTranslation } from 'react-i18next'
import { useQuery } from '@tanstack/react-query'
import type { BinResponse } from '@green-ecolution/backend-client'
import { isValidUuid } from '@green-ecolution/module-kit/api/queries'
import MapPopup from '@green-ecolution/module-kit/components/map-gl/MapPopup'
import ContributedBadges from '@green-ecolution/module-kit/components/general/objects/ContributedBadges'
import { useContributedStates } from '@green-ecolution/module-kit/components/general/objects/useContributedStates'
import { binQueries } from '../../api/queries'
import { BIN_KIND, BINS } from '../../lib/targets'

interface BinPopupViewProps {
  bin: BinResponse
  onClose: () => void
}

export const BinPopupView = ({ bin, onClose }: BinPopupViewProps) => {
  const { t } = useTranslation('bins', { keyPrefix: 'map.popup' })
  const object = { module: BINS, kind: BIN_KIND }
  const states = useContributedStates(object, [bin.id])
  return (
    <MapPopup
      label={t('ariaLabel', { number: bin.number })}
      title={t('title', { number: bin.number })}
      onClose={onClose}
    >
      <ContributedBadges object={object} states={states} id={bin.id} />
      <Link
        to="/bins/$binId"
        params={{ binId: bin.id }}
        className="text-sm font-medium text-green-dark underline-offset-4 hover:underline"
      >
        {t('detailLink')}
      </Link>
    </MapPopup>
  )
}

interface BinPopupProps {
  binId: string
  onClose: () => void
}

// A query error must stay inside the popup: thrown, it would take down the whole map route.
const BinPopup = ({ binId, onClose }: BinPopupProps) => {
  const { t } = useTranslation('bins', { keyPrefix: 'map.popup' })
  const { data: bin, isError } = useQuery(binQueries.detail(binId))

  if (bin) return <BinPopupView bin={bin} onClose={onClose} />
  if (!isValidUuid(binId) || isError) {
    return (
      <MapPopup label={t('notFound')} title={t('notFound')} onClose={onClose}>
        <p className="text-sm text-dark-600">{t('notFoundHint')}</p>
      </MapPopup>
    )
  }
  return null
}

export default BinPopup
