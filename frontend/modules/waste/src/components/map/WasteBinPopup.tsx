import { Link } from '@tanstack/react-router'
import { useTranslation } from 'react-i18next'
import { useQuery } from '@tanstack/react-query'
import type { WasteBinResponse } from '@green-ecolution/backend-client'
import { isValidUuid } from '@green-ecolution/module-kit/api/queries'
import MapPopup from '@green-ecolution/module-kit/components/map-gl/MapPopup'
import { wasteBinQueries } from '../../api/queries'
import FillStateBadge from '../FillStateBadge'

interface WasteBinPopupViewProps {
  bin: WasteBinResponse
  onClose: () => void
}

export const WasteBinPopupView = ({ bin, onClose }: WasteBinPopupViewProps) => {
  const { t } = useTranslation('waste', { keyPrefix: 'map.popup' })
  return (
    <MapPopup
      label={t('ariaLabel', { number: bin.number })}
      title={t('title', { number: bin.number })}
      onClose={onClose}
    >
      <FillStateBadge state={bin.fillState} percent={bin.fillPercent} />
      <Link
        to="/waste-bins/$wasteBinId"
        params={{ wasteBinId: bin.id }}
        className="text-sm font-medium text-green-dark underline-offset-4 hover:underline"
      >
        {t('detailLink')}
      </Link>
    </MapPopup>
  )
}

interface WasteBinPopupProps {
  binId: string
  onClose: () => void
}

// A query error must stay inside the popup: thrown, it would take down the whole map route.
const WasteBinPopup = ({ binId, onClose }: WasteBinPopupProps) => {
  const { t } = useTranslation('waste', { keyPrefix: 'map.popup' })
  const { data: bin, isError } = useQuery(wasteBinQueries.detail(binId))

  if (bin) return <WasteBinPopupView bin={bin} onClose={onClose} />
  if (!isValidUuid(binId) || isError) {
    return (
      <MapPopup label={t('notFound')} title={t('notFound')} onClose={onClose}>
        <p className="text-sm text-dark-600">{t('notFoundHint')}</p>
      </MapPopup>
    )
  }
  return null
}

export default WasteBinPopup
