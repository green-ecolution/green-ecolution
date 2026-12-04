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
  type ChartConfig,
} from '@green-ecolution/ui'
import { clusterQueries } from '../../api/queries'
import TimeSeriesFrame from '@green-ecolution/module-kit/components/general/charts/TimeSeriesFrame'
import {
  timeWindowOptions,
  windowStart,
  type TimeWindowKey,
} from '@green-ecolution/module-kit/components/general/charts/timeWindows'
import { toConditionRows, wateringEventMarkers } from '../../lib/soilMoistureChart'
import { useDateLocale } from '@green-ecolution/module-kit/lib/i18n/useFormatters'

const RANGE_KEYS = ['24h', '7d', '30d'] satisfies TimeWindowKey[]
type RangeKey = (typeof RANGE_KEYS)[number]

const BUCKET_BY_RANGE: Record<RangeKey, 'hour' | 'day'> = {
  '24h': 'hour',
  '7d': 'day',
  '30d': 'day',
}

const SUPPLY_COLOR = '#0072B2'

interface ClusterWaterSupplyChartProps {
  clusterId: string
  hasSensors: boolean
}

const ClusterWaterSupplyChart = ({ clusterId, hasSensors }: ClusterWaterSupplyChartProps) => {
  const { t } = useTranslation('treecluster')
  // Separate from `t` above: timeWindowOptions expects a TFunction<'common'>,
  // and a multi-namespace `t` would default-resolve its unprefixed keys
  // against 'treecluster' instead (namespace order picks the default).
  const { t: tCommon } = useTranslation('common')
  const dateLocale = useDateLocale()
  const [rangeKey, setRangeKey] = useState<RangeKey>('7d')
  const bucket = BUCKET_BY_RANGE[rangeKey]
  const bucketSubtitle: Record<'hour' | 'day', string> = {
    hour: t('waterSupplyChart.subtitleHour'),
    day: t('waterSupplyChart.subtitleDay'),
  }
  const config = {
    supply: { label: t('waterSupplyChart.seriesLabel'), color: SUPPLY_COLOR },
  } satisfies ChartConfig
  // eslint-disable-next-line react-hooks/purity, react-x/purity -- windowStart truncates to the hour, keeping the query key stable
  const from = windowStart(rangeKey, Date.now())
  const { data, isPlaceholderData, error } = useQuery({
    ...clusterQueries.soilMoisture(clusterId, { from, bucket }),
    placeholderData: keepPreviousData,
    enabled: hasSensors,
  })
  if (error) throw error

  const rows = toConditionRows(data?.condition ?? [])
  const soilUnknown = (data?.series.length ?? 0) > 0 && data?.condition.length === 0
  const markers = wateringEventMarkers(data?.wateringEvents ?? [], rows, bucket)
  const thresholds = data?.conditionThresholds

  if (!hasSensors) {
    return (
      <Card variant="outlined">
        <CardHeader>
          <CardTitle>{t('waterSupplyChart.title')}</CardTitle>
        </CardHeader>
        <CardContent>
          <p className="text-sm text-muted-foreground">{t('waterSupplyChart.noSensorsNotice')}</p>
        </CardContent>
      </Card>
    )
  }

  return (
    <Card variant="outlined">
      <CardHeader className="flex flex-row flex-wrap items-start justify-between gap-2">
        <div>
          <CardTitle>{t('waterSupplyChart.title')}</CardTitle>
          <p className="text-xs text-muted-foreground">{bucketSubtitle[bucket]}</p>
        </div>
        <TimeRangeToggle
          options={timeWindowOptions(RANGE_KEYS, tCommon)}
          value={rangeKey}
          onChange={setRangeKey}
        />
      </CardHeader>
      <CardContent>
        {!data ? (
          <Loading
            className="h-[260px] justify-center"
            label={t('waterSupplyChart.loadingLabel')}
          />
        ) : soilUnknown ? (
          <p className="flex h-[260px] items-center justify-center text-center text-sm text-muted-foreground">
            {t('waterSupplyChart.soilUnknownNotice')}
          </p>
        ) : rows.length <= 1 ? (
          <p className="flex h-[260px] items-center justify-center text-sm text-muted-foreground">
            {t('waterSupplyChart.tooFewDataPoints')}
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
              yDomain={[
                (min: number) => Math.max(0, Math.floor(min - 5)),
                (max: number) => Math.ceil(max + 5),
              ]}
            >
              <Area
                dataKey="supplyRange"
                stroke="none"
                fill={SUPPLY_COLOR}
                fillOpacity={0.15}
                connectNulls
                activeDot={false}
                tooltipType="none"
                legendType="none"
              />
              <Line
                type="monotone"
                dataKey="supply"
                stroke={SUPPLY_COLOR}
                strokeWidth={2}
                dot={false}
                activeDot={{ r: 4 }}
                connectNulls
              />
              {/* Two separate conditionals on purpose: Recharts does not reliably render children wrapped in a Fragment. */}
              {thresholds && (
                <ReferenceLine
                  y={thresholds.moderate}
                  stroke="#747474"
                  strokeDasharray="4 4"
                  ifOverflow="extendDomain"
                  label={{
                    value: t('waterSupplyChart.moderateThresholdLabel'),
                    position: 'insideBottomLeft',
                    fontSize: 11,
                  }}
                />
              )}
              {thresholds && (
                <ReferenceLine
                  y={thresholds.critical}
                  stroke="#747474"
                  strokeDasharray="4 4"
                  ifOverflow="extendDomain"
                  label={{
                    value: t('waterSupplyChart.criticalThresholdLabel'),
                    position: 'insideBottomLeft',
                    fontSize: 11,
                  }}
                />
              )}
              {markers.map((event) => (
                <ReferenceLine
                  key={event.wateringPlanId}
                  x={event.ts}
                  stroke="#747474"
                  strokeDasharray="4 4"
                  label={{
                    value: t('waterSupplyChart.wateredOnLabel', {
                      date: format(event.date, 'dd.MM.', { locale: dateLocale }),
                    }),
                    angle: -90,
                    position: 'insideTopRight',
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

export default ClusterWaterSupplyChart
