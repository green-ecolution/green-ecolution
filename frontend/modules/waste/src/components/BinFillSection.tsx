import { useId } from 'react'
import { format } from 'date-fns'
import { useTranslation } from 'react-i18next'
import { Card, CardContent, CardHeader, CardTitle, DetailedList } from '@green-ecolution/ui'
import type { BinStateResponse } from '@green-ecolution/backend-client'
import { useDateLocale } from '@green-ecolution/module-kit/lib/i18n/useFormatters'

interface BinFillSectionProps {
  state?: BinStateResponse
  loading?: boolean
}

const BinFillSection = ({ state, loading }: BinFillSectionProps) => {
  const { t } = useTranslation('waste')
  const dateLocale = useDateLocale()
  const headingId = useId()
  if (!state) {
    return loading ? (
      <div aria-hidden className="h-48 animate-pulse rounded-2xl bg-dark-50" />
    ) : null
  }

  const formatDateTime = (value: string) =>
    format(new Date(value), 'dd.MM.yyyy, HH:mm', { locale: dateLocale })

  const details = [
    {
      label: t('detail.fill.levelLabel'),
      value:
        state.fillPercent != null
          ? t('units.percent', { value: state.fillPercent })
          : t('detail.fill.noMeasurement'),
    },
    {
      label: t('detail.fill.lastMeasurementLabel'),
      value: state.fillMeasuredAt
        ? formatDateTime(state.fillMeasuredAt)
        : t('detail.fill.noMeasurement'),
    },
    {
      label: t('detail.fill.lastEmptiedLabel'),
      value: state.lastEmptiedAt
        ? formatDateTime(state.lastEmptiedAt)
        : t('detail.fill.neverEmptied'),
    },
  ]

  return (
    <section aria-labelledby={headingId}>
      <Card variant="outlined" className="h-full">
        <CardHeader>
          <CardTitle asChild>
            <h2 id={headingId}>{t('detail.fill.title')}</h2>
          </CardTitle>
        </CardHeader>
        <CardContent>
          <DetailedList details={details} columns={1} />
        </CardContent>
      </Card>
    </section>
  )
}

export default BinFillSection
