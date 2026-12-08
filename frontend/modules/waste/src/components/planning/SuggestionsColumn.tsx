import { useState } from 'react'
import { useQuery } from '@tanstack/react-query'
import { Link, useNavigate } from '@tanstack/react-router'
import { FolderPlus, Trash2 } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import {
  Button,
  Checkbox,
  KanbanCard,
  KanbanColumn,
  KanbanColumnEmpty,
  KanbanColumnHeader,
} from '@green-ecolution/ui'
import {
  PlanStatus,
  type BinResponse,
  type BinStateResponse,
} from '@green-ecolution/backend-client'
import { binQueries } from '@green-ecolution/module-bins/public'
import { usePlanDraft } from '@green-ecolution/module-kit/store/form/useFormDraft'
import type { PlanForm } from '@green-ecolution/module-kit/schema/planSchema'
import { useHasPermission } from '@green-ecolution/module-kit/lib/auth/useHasPermission'
import { useBinStates } from '../../api/states'
import { WASTE } from '../../lib/targets'
import FillStateBadge from '../FillStateBadge'

const SuggestionsColumn = () => {
  // Same source and rule as the badges and the picker's "select all full", so the column never disagrees with them.
  const binsQuery = useQuery(binQueries.markers())
  const statesQuery = useBinStates(binsQuery.data?.map(({ id }) => id) ?? [])
  const [selected, setSelected] = useState<string[]>([])
  const draft = usePlanDraft<PlanForm>('create')
  const navigate = useNavigate()
  const canBundle = useHasPermission(['collection_plan:create'])
  const { t } = useTranslation(['waste', 'common'])

  const { states } = statesQuery
  const bins = (binsQuery.data ?? []).filter((bin) => states?.[bin.id]?.fillState === 'full')
  const isError = binsQuery.isError || statesQuery.isError
  const isSuccess = binsQuery.isSuccess && (binsQuery.data.length === 0 || states !== undefined)
  const retry = () => {
    if (binsQuery.isError) void binsQuery.refetch()
    if (statesQuery.isError) void statesQuery.refetch()
  }

  const toggle = (binId: string, isSelected: boolean) =>
    setSelected((prev) => (isSelected ? [...prev, binId] : prev.filter((id) => id !== binId)))

  const bundleIntoPlan = () => {
    draft.setData({
      module: WASTE,
      date: new Date(),
      description: '',
      transporterId: '',
      trailerId: undefined,
      transporterTankUsed: true,
      stopIds: selected,
      status: PlanStatus.Planned,
      driverIds: [],
      startPointName: '',
    })
    navigate({ to: '/plans/new', search: { module: WASTE } }).catch((error) =>
      console.error('Navigation failed:', error),
    )
  }

  return (
    <KanbanColumn tone="suggestion" aria-label={t('planning.suggestions.ariaLabel')}>
      <KanbanColumnHeader
        icon={<Trash2 />}
        title={t('planning.suggestions.title')}
        count={bins.length}
      />
      {isError && (
        <KanbanColumnEmpty>
          {t('planning.suggestions.loadError')}
          <Button
            type="button"
            size="sm"
            variant="outline"
            className="mt-2 bg-white"
            onClick={retry}
          >
            {t('common:actions.retry')}
          </Button>
        </KanbanColumnEmpty>
      )}
      {isSuccess && bins.length === 0 && (
        <KanbanColumnEmpty>{t('planning.suggestions.emptyMessage')}</KanbanColumnEmpty>
      )}
      {bins.map((bin) => (
        <BinSuggestionCard
          key={bin.id}
          bin={bin}
          state={states?.[bin.id]}
          selected={selected.includes(bin.id)}
          onSelectedChange={canBundle ? (isSelected) => toggle(bin.id, isSelected) : undefined}
        />
      ))}
      {bins.length > 0 && canBundle && (
        <Button
          type="button"
          size="sm"
          variant="outline"
          disabled={selected.length === 0}
          onClick={bundleIntoPlan}
          className="bg-white"
        >
          <FolderPlus className="size-4" />
          {t('planning.suggestions.bundleButtonLabel')}
          {selected.length > 0 && <span className="tabular-nums">({selected.length})</span>}
        </Button>
      )}
    </KanbanColumn>
  )
}

interface BinSuggestionCardProps {
  bin: BinResponse
  state?: BinStateResponse
  selected: boolean
  /** Omit to render the card read-only. */
  onSelectedChange?: (selected: boolean) => void
}

const BinSuggestionCard = ({ bin, state, selected, onSelectedChange }: BinSuggestionCardProps) => {
  const { t } = useTranslation('waste')

  const toggleOnCardClick = (event: React.MouseEvent) => {
    // The link keeps navigating and the checkbox toggles itself; don't toggle twice.
    if ((event.target as HTMLElement).closest('a, [role="checkbox"]')) return
    onSelectedChange?.(!selected)
  }

  return (
    <KanbanCard
      className={`flex items-start gap-3 ${onSelectedChange ? 'cursor-pointer' : ''}`}
      onClick={onSelectedChange ? toggleOnCardClick : undefined}
    >
      {onSelectedChange && (
        <Checkbox
          checked={selected}
          onCheckedChange={(checked) => onSelectedChange(checked === true)}
          aria-label={t('planning.suggestionCard.selectAriaLabel', { number: bin.number })}
          className="mt-0.5"
        />
      )}
      <div className="min-w-0">
        <Link
          to="/bins/$binId"
          params={{ binId: bin.id }}
          className="font-lato font-semibold tabular-nums text-dark hover:underline"
        >
          {bin.number}
        </Link>
        <div className="mt-1 flex flex-wrap items-center gap-2 text-sm text-dark-600">
          <FillStateBadge state={state} />
          <span className="tabular-nums">{t('units.liters', { value: bin.volumeLiters })}</span>
        </div>
      </div>
    </KanbanCard>
  )
}

export default SuggestionsColumn
