import { Link } from '@tanstack/react-router'
import { Cpu, Package } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { ListCard } from '@green-ecolution/ui'
import { highlightMatch } from '@green-ecolution/module-kit/lib/highlightMatch'
import ContributedBadges from '@green-ecolution/module-kit/components/general/objects/ContributedBadges'
import type { ContributedStates } from '@green-ecolution/module-kit/components/general/objects/useContributedStates'
import type { Bin } from '../api/client'
import { BIN_KIND, BINS } from '../lib/targets'

interface BinCardProps {
  bin: Bin
  query?: string
  states: ContributedStates
}

const object = { module: BINS, kind: BIN_KIND }

const BinCard = ({ bin, query = '', states }: BinCardProps) => {
  const { t } = useTranslation('bins')

  return (
    <ListCard asChild className="@container">
      <Link to="/bins/$binId" params={{ binId: bin.id }}>
        <div className="flex flex-wrap items-center gap-x-3 gap-y-1">
          <span className="font-lato text-lg font-bold tabular-nums">
            <span className="sr-only">{t('card.numberSrLabel')}</span>
            <span>{highlightMatch(bin.number, query)}</span>
          </span>
          <ContributedBadges object={object} states={states} id={bin.id} />
        </div>

        <div className="flex flex-wrap items-center gap-x-6 gap-y-1 text-sm text-dark-600">
          <span className="flex items-center gap-2">
            <Package aria-hidden className="size-4" />
            <span className="sr-only">{t('card.volumeSrLabel')}</span>
            {t('units.liters', { value: bin.volumeLiters })}
          </span>
          <span className="flex min-w-0 items-center gap-2">
            <Cpu aria-hidden className="size-4 shrink-0" />
            <span className="sr-only">{t('card.sensorSrLabel')}</span>
            <span className="truncate">{bin.sensorId ?? t('card.noSensor')}</span>
          </span>
        </div>
      </Link>
    </ListCard>
  )
}

export default BinCard
