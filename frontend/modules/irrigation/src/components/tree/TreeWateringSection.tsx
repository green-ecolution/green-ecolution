import { lazy, Suspense } from 'react'
import { format } from 'date-fns'
import { useTranslation } from 'react-i18next'
import { StatusCard } from '@green-ecolution/ui'
import type { TreeStateResponse } from '@green-ecolution/backend-client'
import StatusCardGrid from '@green-ecolution/module-kit/components/general/StatusCardGrid'
import { useDateLocale } from '@green-ecolution/module-kit/lib/i18n/useFormatters'
import { useWateringStatusDetails } from '../../hooks/details/useDetailsForWateringStatus'

// The card loads the group through the API client, which the manifest may not import statically.
const TreeClusterCard = lazy(() => import('./TreeClusterCard'))

interface TreeWateringSectionProps {
  id: string
  state?: TreeStateResponse
  loading?: boolean
}

const TreeWateringSection = ({ state, loading }: TreeWateringSectionProps) => {
  const { t } = useTranslation('irrigation', { keyPrefix: 'tree.kpi' })
  const dateLocale = useDateLocale()
  const getWateringStatusDetails = useWateringStatusDetails()
  if (!state) {
    return loading ? (
      <div aria-hidden className="h-48 animate-pulse rounded-2xl bg-dark-50" />
    ) : null
  }

  const wateringStatus = getWateringStatusDetails(state.wateringStatus)
  const cardSkeleton = <div aria-hidden className="h-32 animate-pulse rounded-2xl bg-dark-50" />

  return (
    <>
      <StatusCardGrid className="lg:grid-cols-2">
        <li className="h-full">
          <StatusCard
            size="compact"
            status={wateringStatus.color}
            indicator="dot"
            label={t('wateringStatusLabel')}
            value={wateringStatus.label}
          />
        </li>
        <li className="h-full">
          <StatusCard
            size="compact"
            label={t('lastWateredLabel')}
            value={
              state.lastWatered
                ? format(new Date(state.lastWatered), 'dd.MM.yyyy', { locale: dateLocale })
                : '—'
            }
            info={t('lastWateredInfo')}
          />
        </li>
      </StatusCardGrid>
      <Suspense fallback={cardSkeleton}>
        <TreeClusterCard state={state} />
      </Suspense>
    </>
  )
}

export default TreeWateringSection
