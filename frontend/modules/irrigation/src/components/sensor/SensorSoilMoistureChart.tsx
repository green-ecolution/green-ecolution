import { useState } from 'react'
import { useQuery, keepPreviousData } from '@tanstack/react-query'
import { format } from 'date-fns'
import { useTranslation } from 'react-i18next'
import { Area, Line, ReferenceLine } from 'recharts'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
  Loading,
  TimeRangeToggle,
  cn,
  type ChartConfig,
} from '@green-ecolution/ui'
import { sensorQueries } from '@green-ecolution/module-kit/api/queries'
import {
  compactCardContent,
  compactCardHeader,
  compactCardTitle,
} from '@green-ecolution/module-kit/components/sensor/detail/cardDensity'
import TimeSeriesFrame from '@green-ecolution/module-kit/components/general/charts/TimeSeriesFrame'
import {
  timeWindowOptions,
  windowStart,
  type TimeWindowKey,
} from '@green-ecolution/module-kit/components/general/charts/timeWindows'
import { useDateLocale } from '@green-ecolution/module-kit/lib/i18n/useFormatters'
import type { SensorResponse } from '@green-ecolution/backend-client'
import { sensorSoilMoistureQuery } from '../../api/queries'
import { depthColor, toChartRows, wateringEventMarkers } from '../../lib/soilMoistureChart'

const RANGE_KEYS = ['24h', '7d', '30d'] satisfies TimeWindowKey[]
type RangeKey = (typeof RANGE_KEYS)[number]

const BUCKET_BY_RANGE: Record<RangeKey, 'hour' | 'day'> = {
  '24h': 'hour',
  '7d': 'day',
  '30d': 'day',
}

interface SensorSoilMoistureChartProps {
  sensor: SensorResponse
}

const SensorSoilMoistureChart = ({ sensor }: SensorSoilMoistureChartProps) => {
  const { t } = useTranslation('irrigation')
  // Separate from `t` above: timeWindowOptions expects a TFunction<'common'>,
  // and a multi-namespace `t` would default-resolve its unprefixed keys
  // against 'sensor' instead (namespace order picks the default).
  const { t: tCommon } = useTranslation('common')
  const dateLocale = useDateLocale()
  const [rangeKey, setRangeKey] = useState<RangeKey>('7d')
  const bucket = BUCKET_BY_RANGE[rangeKey]
  const bucketSubtitle: Record<'hour' | 'day', string> = {
    hour: t('sensor.soilMoistureChart.subtitleHour'),
    day: t('sensor.soilMoistureChart.subtitleDay'),
  }
  // eslint-disable-next-line react-hooks/purity, react-x/purity -- windowStart truncates to the hour, keeping the query key stable
  const from = windowStart(rangeKey, Date.now())
  const { data: model } = useQuery(sensorQueries.model(sensor.model.id))
  const hasSoilMoisture = (model?.abilities ?? []).some((a) => a.ability === 'soil_moisture')
  const { data, isPlaceholderData, error } = useQuery({
    ...sensorSoilMoistureQuery(sensor.id, { from, bucket }),
    placeholderData: keepPreviousData,
    enabled: hasSoilMoisture,
  })
  const { data: quality } = useQuery(sensorQueries.dataQuality(sensor.id))
  if (error) throw error
  if (!hasSoilMoisture) return null

  const rows = toChartRows(data?.series ?? [])
  const depths = (data?.series ?? []).map((s) => s.depthCm)
  const config = Object.fromEntries(
    depths.map((depth, index) => [
      `mean_${depth}`,
      {
        label: t('sensor.soilMoistureChart.depthSeriesLabel', { depth }),
        color: depthColor(depth, index),
      },
    ]),
  ) satisfies ChartConfig
  const criticalByDepth = new Map((data?.thresholds ?? []).map((t) => [t.depthCm, t.critical]))
  const markers = wateringEventMarkers(data?.wateringEvents ?? [], rows, bucket)
  // Flagged values never enter the series, so the marker shows when data was
  // discarded rather than what it was.
  const discardedAt =
    rows.length <= 1
      ? []
      : [
          ...new Set(
            (quality?.issues ?? [])
              .map((issue) => new Date(issue.recordedAt).getTime())
              .filter((ts) => ts >= rows[0].ts && ts <= rows[rows.length - 1].ts),
          ),
        ]

  return (
    <Card variant="outlined">
      <CardHeader
        className={cn(compactCardHeader, 'flex-row flex-wrap items-start justify-between gap-2')}
      >
        <div>
          <CardTitle className={compactCardTitle}>{t('sensor.soilMoistureChart.title')}</CardTitle>
          <p className="text-xs text-muted-foreground">{bucketSubtitle[bucket]}</p>
        </div>
        <TimeRangeToggle
          options={timeWindowOptions(RANGE_KEYS, tCommon)}
          value={rangeKey}
          onChange={setRangeKey}
        />
      </CardHeader>
      <CardContent className={compactCardContent}>
        {!data ? (
          <Loading
            className="h-[260px] justify-center"
            label={t('sensor.soilMoistureChart.loadingLabel')}
          />
        ) : rows.length <= 1 ? (
          <p className="rounded-xl bg-dark-50 px-4 py-6 text-center text-sm text-muted-foreground">
            {t('sensor.soilMoistureChart.tooFewDataPoints')}
          </p>
        ) : (
          <div
            className="transition-opacity duration-200"
            style={{ opacity: isPlaceholderData ? 0.6 : 1 }}
            aria-busy={isPlaceholderData}
          >
            <TimeSeriesFrame
              config={config}
              data={rows}
              className="h-[260px] w-full"
              yDomain={[(min: number) => Math.floor(min - 1), (max: number) => Math.ceil(max + 1)]}
              legend
            >
              {depths.map((depth, index) => (
                <Area
                  key={`range_${depth}`}
                  dataKey={`range_${depth}`}
                  stroke="none"
                  fill={depthColor(depth, index)}
                  fillOpacity={0.15}
                  connectNulls
                  activeDot={false}
                  tooltipType="none"
                  legendType="none"
                />
              ))}
              {depths.map((depth, index) => (
                <Line
                  key={`mean_${depth}`}
                  type="monotone"
                  dataKey={`mean_${depth}`}
                  stroke={depthColor(depth, index)}
                  strokeWidth={2}
                  dot={false}
                  activeDot={{ r: 4 }}
                  connectNulls
                />
              ))}
              {depths.map((depth, index) => {
                const critical = criticalByDepth.get(depth)
                return critical != null ? (
                  <ReferenceLine
                    key={`critical_${depth}`}
                    y={critical}
                    stroke={depthColor(depth, index)}
                    strokeDasharray="4 4"
                    ifOverflow="extendDomain"
                  />
                ) : null
              })}
              {markers.map((event) => (
                <ReferenceLine
                  key={event.wateringPlanId}
                  x={event.ts}
                  stroke="#747474"
                  strokeDasharray="4 4"
                  label={{
                    value: t('sensor.soilMoistureChart.wateredOnLabel', {
                      date: format(event.date, 'dd.MM.', { locale: dateLocale }),
                    }),
                    angle: -90,
                    position: 'insideTopRight',
                    fontSize: 11,
                  }}
                />
              ))}
              {discardedAt.map((ts) => (
                <ReferenceLine
                  key={`discarded_${ts}`}
                  x={ts}
                  stroke="#D55E00"
                  strokeDasharray="2 3"
                  label={{
                    value: t('sensor.soilMoistureChart.discardedLabel'),
                    angle: -90,
                    position: 'insideBottomRight',
                    fontSize: 11,
                  }}
                />
              ))}
            </TimeSeriesFrame>
          </div>
        )}
      </CardContent>
    </Card>
  )
}

export default SensorSoilMoistureChart
