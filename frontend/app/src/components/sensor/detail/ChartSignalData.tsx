import { useState } from 'react'
import { sensorQueries } from '@green-ecolution/module-kit/api/queries'
import { keepPreviousData, useQuery } from '@tanstack/react-query'
import { useTranslation } from 'react-i18next'
import { Area } from 'recharts'
import { Loading, TimeRangeToggle, type ChartConfig } from '@green-ecolution/ui'
import TimeSeriesFrame from '@green-ecolution/module-kit/components/general/charts/TimeSeriesFrame'
import {
  timeWindowOptions,
  windowStart,
  type TimeWindowKey,
} from '@green-ecolution/module-kit/components/general/charts/timeWindows'

const PER_PAGE = 5000

// Raw, unbucketed readings: an all-time window would fetch and draw thousands of points.
const RANGE_KEYS = ['24h', '7d', '30d'] satisfies TimeWindowKey[]
type RangeKey = (typeof RANGE_KEYS)[number]

interface ChartSignalDataProps {
  sensorId: string
}

const ChartSignalData: React.FC<ChartSignalDataProps> = ({ sensorId }) => {
  const { t } = useTranslation('sensor')
  // Separate from `t` above: timeWindowOptions expects a TFunction<'common'>,
  // and a multi-namespace `t` would default-resolve its unprefixed keys
  // against 'sensor' instead (namespace order picks the default).
  const { t: tCommon } = useTranslation('common')
  const chartConfig = {
    rssi: { label: t('signalChart.seriesLabel'), color: '#4C7741' },
  } satisfies ChartConfig
  const [selectedWindow, setSelectedWindow] = useState<RangeKey>('7d')
  // eslint-disable-next-line react-hooks/purity, react-x/purity -- windowStart truncates to the hour, keeping the query key stable
  const from = windowStart(selectedWindow, Date.now())
  const {
    data: sensorDataRes,
    isPlaceholderData,
    error,
  } = useQuery({
    ...sensorQueries.data(sensorId, { from, perPage: PER_PAGE }),
    placeholderData: keepPreviousData,
  })
  if (error) throw error

  // Plot against the reading timestamp (numeric X axis) rather than a formatted
  // date string: same-day readings would otherwise collapse to one category and
  // the tooltip would stick to the first point.
  const signalData = (sensorDataRes?.data ?? [])
    .filter((entry) => typeof entry.signal?.rssiDbm === 'number')
    .map((entry) => ({
      ts: new Date(entry.updatedAt).getTime(),
      rssi: entry.signal!.rssiDbm,
    }))
    .sort((a, b) => a.ts - b.ts)

  return (
    <div>
      <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
        <p className="text-xs text-muted-foreground">{t('signalChart.subtitle')}</p>
        <TimeRangeToggle
          options={timeWindowOptions(RANGE_KEYS, tCommon)}
          value={selectedWindow}
          onChange={setSelectedWindow}
        />
      </div>
      {!sensorDataRes ? (
        <Loading className="h-[180px] justify-center" label={t('signalChart.loadingLabel')} />
      ) : signalData.length <= 1 ? (
        <p className="rounded-xl bg-dark-50 px-4 py-6 text-center text-sm text-muted-foreground">
          {t('signalChart.tooFewDataPoints')}
        </p>
      ) : (
        <div
          className="transition-opacity duration-200"
          style={{ opacity: isPlaceholderData ? 0.6 : 1 }}
          aria-busy={isPlaceholderData}
        >
          <TimeSeriesFrame
            config={chartConfig}
            data={signalData}
            className="h-[180px] w-full"
            yDomain={['dataMin - 2', 'dataMax + 2']}
          >
            <defs>
              <linearGradient id="fillRssi" x1="0" y1="0" x2="0" y2="1">
                <stop offset="5%" stopColor="var(--color-rssi)" stopOpacity={0.25} />
                <stop offset="95%" stopColor="var(--color-rssi)" stopOpacity={0.03} />
              </linearGradient>
            </defs>
            <Area
              type="monotone"
              dataKey="rssi"
              stroke="var(--color-rssi)"
              strokeWidth={2}
              fill="url(#fillRssi)"
              dot={false}
              activeDot={{ r: 4 }}
            />
          </TimeSeriesFrame>
        </div>
      )}
    </div>
  )
}

export default ChartSignalData
