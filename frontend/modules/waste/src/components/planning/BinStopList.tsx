import { useSuspenseQuery } from '@tanstack/react-query'
import { Link } from '@tanstack/react-router'
import { Package } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { ListCard } from '@green-ecolution/ui'
import { defineStopList } from '@green-ecolution/module-kit/components/planning/defineStopList'
import { wasteBinQueries } from '../../api/queries'
import type { WasteBin } from '../../api/client'
import FillStateBadge from '../FillStateBadge'

const StopBin = ({ bin }: { bin: WasteBin }) => {
  const { t } = useTranslation('waste')
  return (
    <ListCard asChild className="@container">
      <Link to="/bins/$binId" params={{ binId: bin.id }}>
        <div className="flex flex-wrap items-center gap-x-3 gap-y-1">
          <span className="font-lato text-lg font-bold tabular-nums">
            <span className="sr-only">{t('card.numberSrLabel')}</span>
            {bin.number}
          </span>
          <FillStateBadge state={bin.fillState} percent={bin.fillPercent} />
        </div>
        <span className="flex items-center gap-2 text-sm text-dark-600">
          <Package aria-hidden className="size-4" />
          <span className="sr-only">{t('card.volumeSrLabel')}</span>
          {t('units.liters', { value: bin.volumeLiters })}
        </span>
      </Link>
    </ListCard>
  )
}

const BinStopList = defineStopList({
  useStops: (stopIds) => useSuspenseQuery(wasteBinQueries.byIds(stopIds)).data,
  getKey: (bin) => bin.id,
  Item: ({ item }) => <StopBin bin={item} />,
  emptyMessage: 'waste:planning.stopList.emptyMessage',
})

export default BinStopList
