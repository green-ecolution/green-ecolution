import { Sprout } from 'lucide-react'
import { Link } from '@tanstack/react-router'
import { useTranslation } from 'react-i18next'
import { ListCard } from '@green-ecolution/ui'
import SensorIcon from '@green-ecolution/module-kit/components/icons/Sensor'
import ContributedBadges from '@green-ecolution/module-kit/components/general/objects/ContributedBadges'
import ContributedListLines from '@green-ecolution/module-kit/components/general/objects/ContributedListLines'
import type { ContributedStates } from '@green-ecolution/module-kit/components/general/objects/useContributedStates'
import { highlightMatch } from '@green-ecolution/module-kit/lib/highlightMatch'
import type { Tree } from '../api/client'
import { treeObject } from '../lib/targets'

interface TreeCardProps {
  tree: Tree
  states: ContributedStates
  query?: string
}

const TreeCard = ({ tree, states, query = '' }: TreeCardProps) => {
  const { t } = useTranslation('trees')

  return (
    <ListCard asChild className="@container">
      <Link to="/trees/$treeId" params={{ treeId: tree.id }}>
        <div className="flex flex-wrap items-baseline gap-x-3 gap-y-1">
          <span className="font-lato text-lg font-bold tabular-nums">
            <span className="sr-only">{t('card.numberSrLabel')}</span>
            {highlightMatch(tree.number || t('card.numberUnknown'), query)}
          </span>
          <span className="text-base font-medium text-dark-800">
            {highlightMatch(tree.species, query)}
          </span>
          <ContributedBadges object={treeObject} states={states} id={tree.id} />
        </div>

        <div className="flex flex-wrap items-center gap-x-6 gap-y-1 text-sm text-dark-600">
          <span className="flex items-center gap-2">
            <SensorIcon aria-hidden className="size-4" />
            <span className="sr-only">{t('card.sensorSrLabel')}</span>
            {tree.sensor?.id ?? t('card.sensorUnassigned')}
          </span>
          <span className="flex items-center gap-2">
            <Sprout aria-hidden className="size-4" />
            <span className="sr-only">{t('card.plantingYearSrLabel')}</span>
            <span className="tabular-nums">{tree.plantingYear}</span>
          </span>
          <ContributedListLines object={treeObject} states={states} id={tree.id} />
        </div>
      </Link>
    </ListCard>
  )
}

export default TreeCard
