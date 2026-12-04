import { format } from 'date-fns'
import { CartesianGrid, ComposedChart, XAxis, YAxis, type LegendPayload } from 'recharts'
import {
  ChartContainer,
  ChartLegend,
  ChartLegendContent,
  ChartTooltip,
  ChartTooltipContent,
  type ChartConfig,
} from '@green-ecolution/ui'
import { useDateLocale } from '../../../lib/i18n/useFormatters'

const DAY_MS = 24 * 60 * 60 * 1000

type YDomainBound = string | number | ((value: number) => number)

interface TimeSeriesFrameProps {
  config: ChartConfig
  /** Rows must carry `ts` (epoch ms). */
  data: Record<string, unknown>[]
  yDomain?: [YDomainBound, YDomainBound]
  className?: string
  legend?: boolean
  children: React.ReactNode
}

/** Shared scaffold for time-series charts: numeric time axis, grid, tooltip. */
const TimeSeriesFrame = ({
  config,
  data,
  yDomain = ['auto', 'auto'],
  className = 'h-[220px] w-full',
  legend = false,
  children,
}: TimeSeriesFrameProps) => {
  const dateLocale = useDateLocale()
  const ts = data.map((row) => row.ts as number)
  const spanMs = ts.length > 1 ? ts[ts.length - 1] - ts[0] : 0
  const tickPattern = spanMs > 2 * DAY_MS ? 'dd.MM.' : 'HH:mm'

  return (
    <ChartContainer config={config} className={className}>
      <ComposedChart data={data} margin={{ top: 8, right: 12, left: 0, bottom: 0 }}>
        <CartesianGrid vertical={false} strokeDasharray="3 3" />
        <XAxis
          dataKey="ts"
          type="number"
          scale="time"
          domain={['dataMin', 'dataMax']}
          tickLine={false}
          axisLine={false}
          tickMargin={8}
          minTickGap={40}
          tickFormatter={(value) =>
            format(new Date(value as number), tickPattern, { locale: dateLocale })
          }
        />
        <YAxis tickLine={false} axisLine={false} width={40} tickMargin={4} domain={yDomain} />
        <ChartTooltip
          content={
            <ChartTooltipContent
              labelFormatter={(_, payload) => {
                const point = payload?.[0] as { payload?: { ts?: number } } | undefined
                const pointTs = point?.payload?.ts
                return pointTs
                  ? format(new Date(pointTs), 'dd.MM.yyyy HH:mm', { locale: dateLocale })
                  : ''
              }}
            />
          }
        />
        {legend && (
          <ChartLegend
            content={({ payload }: { payload?: readonly LegendPayload[] }) => (
              // Recharts still hands legendType="none" series (e.g. min-max
              // bands) to custom content; only config-labelled series belong
              // in the legend.
              <ChartLegendContent
                payload={payload?.filter((item) => String(item.dataKey) in config)}
              />
            )}
          />
        )}
        {children}
      </ComposedChart>
    </ChartContainer>
  )
}

export default TimeSeriesFrame
