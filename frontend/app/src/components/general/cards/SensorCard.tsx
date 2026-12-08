import { CalendarDays, Link2, Link2Off, MapPin, Radio } from 'lucide-react'
import { format, formatDistanceToNow } from 'date-fns'
import type { Sensor } from '@green-ecolution/module-kit/api/backendApi'
import { Link } from '@tanstack/react-router'
import React from 'react'
import { useTranslation } from 'react-i18next'
import { Badge, ListCard } from '@green-ecolution/ui'
import { useSensorStatusDetails } from '@green-ecolution/module-kit/hooks/details/useDetailsForSensorStatus'
import {
  useDataQualityDetails,
  hasQualityWarning,
} from '@green-ecolution/module-kit/hooks/details/useDetailsForDataHealth'
import { useDateLocale } from '@green-ecolution/module-kit/lib/i18n/useFormatters'
import ContributedSensorLines from '@green-ecolution/module-kit/components/general/objects/ContributedSensorLines'
import type { ContributedStates } from '@green-ecolution/module-kit/components/general/objects/useContributedStates'
import { highlightMatch } from '@green-ecolution/module-kit/lib/highlightMatch'

interface SensorCardProps {
  sensor: Sensor
  query?: string
  taskStates?: ContributedStates
}

const SensorCard: React.FC<SensorCardProps> = ({ sensor, query = '', taskStates }) => {
  const { t } = useTranslation(['sensor', 'common'])
  const dateLocale = useDateLocale()
  const getSensorStatusDetails = useSensorStatusDetails()
  const getDataQualityDetails = useDataQualityDetails()
  const statusDetails = getSensorStatusDetails(sensor.status)
  const createdDate = sensor.createdAt
    ? format(new Date(sensor.createdAt), 'dd.MM.yyyy', { locale: dateLocale })
    : t('common:state.noData')
  const lastReading = sensor.latestData?.updatedAt
    ? formatDistanceToNow(sensor.latestData.updatedAt, { locale: dateLocale, addSuffix: true })
    : t('common:state.noData')

  return (
    <ListCard asChild className="@container">
      <Link to="/sensors/$sensorId" params={{ sensorId: sensor.id }}>
        <div className="flex flex-wrap items-baseline gap-x-3 gap-y-1">
          <span className="flex items-center gap-2.5">
            <span
              aria-hidden
              title={statusDetails.label}
              className="size-2.5 shrink-0 rounded-full"
              style={{ backgroundColor: statusDetails.colorHex }}
            />
            <span className="font-lato text-lg font-bold tabular-nums">
              <span className="sr-only">{t('card.idSrLabel')}</span>
              {highlightMatch(sensor.id, query)}
            </span>
          </span>
          <span className="text-base font-medium text-dark-800">
            {highlightMatch(sensor.model?.name ?? t('card.modelUnknown'), query)}
          </span>
          <Badge variant={statusDetails.color}>
            <span className="sr-only">{t('card.statusSrLabel')}</span>
            {statusDetails.label}
          </Badge>
          {hasQualityWarning(sensor) && (
            <Badge variant={getDataQualityDetails(sensor).color}>
              {getDataQualityDetails(sensor).label}
            </Badge>
          )}
        </div>

        <div className="flex flex-wrap items-center gap-x-6 gap-y-1 text-sm text-dark-600">
          <span className="flex items-center gap-2">
            {sensor.target ? (
              <Link2 aria-hidden className="size-4" />
            ) : (
              <Link2Off aria-hidden className="size-4" />
            )}
            <span className="sr-only">{t('card.attachedSrLabel')}</span>
            {sensor.target ? t('card.attached') : t('card.unattached')}
          </span>
          {sensor.targetLabel && (
            <span className="flex items-center gap-2">
              <MapPin aria-hidden className="size-4" />
              <span className="sr-only">{t('card.targetLabelSrLabel')}</span>
              {highlightMatch(sensor.targetLabel, query)}
            </span>
          )}
          <span className="flex items-center gap-2">
            <Radio aria-hidden className="size-4" />
            <span className="sr-only">{t('card.lastUpdateLabel')}</span>
            {lastReading}
          </span>
          {/* Secondary fact, dropped as the card narrows so the row never wraps. */}
          <span className="hidden items-center gap-2 @min-[30rem]:flex">
            <CalendarDays aria-hidden className="size-4" />
            <span className="sr-only">{t('card.createdAtLabel')}</span>
            {createdDate}
          </span>
        </div>

        {sensor.target && (
          <div className="flex flex-wrap items-center gap-x-6 gap-y-1 text-sm text-dark-600">
            <ContributedSensorLines target={sensor.target} states={taskStates} />
          </div>
        )}
      </Link>
    </ListCard>
  )
}

export default SensorCard
