import { useQuery } from '@tanstack/react-query'
import { Link, type LinkProps } from '@tanstack/react-router'
import { useTranslation } from 'react-i18next'
import { StatusCard, type StatusVariant } from '@green-ecolution/ui'
import { PlanStatus, type SeverityResponse } from '@green-ecolution/backend-client'
import { dashboardQuery } from '@green-ecolution/module-kit/api/queries'
import { figureSlotFor } from '@green-ecolution/module-kit/modules/dashboard'
import { useActiveModules } from '@green-ecolution/module-kit/modules/useActiveModules'
import { routerLink } from './routerLink'
import { useTodayPlans } from './useTodayPlans'

const statusOf: Record<SeverityResponse, StatusVariant> = {
  critical: 'red',
  warning: 'yellow',
}

interface FigureProps {
  label: string
  count: number
  severity?: SeverityResponse | null
  description?: string
  link: LinkProps
}

const Figure = ({ label, count, severity, description, link }: FigureProps) => {
  const { t } = useTranslation('dashboard')
  const status = count > 0 && severity ? statusOf[severity] : 'default'
  return (
    <li>
      <Link
        {...link}
        aria-label={
          description
            ? t('figures.openListDescribed', { label, count, description })
            : t('figures.openList', { label, count })
        }
        className="block h-full rounded-xl transition-shadow duration-base ease-out hover:shadow-cards focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 motion-reduce:transition-none"
      >
        <StatusCard
          size="compact"
          label={label}
          value={count}
          status={status}
          indicator={status === 'default' ? 'none' : 'dot'}
          description={description}
        />
      </Link>
    </li>
  )
}

const PlansTodayFigure = () => {
  const { t } = useTranslation('dashboard')
  const { modules, plans, isPending, isError } = useTodayPlans()
  if (modules.length === 0 || isPending || isError) return null

  const active = plans.filter(({ plan }) => plan.status === PlanStatus.Active).length
  const planned = plans.filter(({ plan }) => plan.status === PlanStatus.Planned).length
  return (
    <Figure
      label={t('figures.plansToday')}
      count={active + planned}
      description={t('figures.plansTodayDescription', { active, planned })}
      link={{ to: '/plans' }}
    />
  )
}

const FigureSkeleton = () => (
  <ul aria-hidden className="grid grid-cols-2 gap-3 lg:grid-cols-4 lg:gap-4">
    {[0, 1, 2, 3].map((index) => (
      <li
        key={index}
        className="h-24 animate-pulse rounded-xl bg-dark-50 motion-reduce:animate-none"
      />
    ))}
  </ul>
)

/** Module and core figures from the dashboard endpoint, followed by today's plans. */
const FigureRow = () => {
  const { t, i18n } = useTranslation('dashboard')
  const { manifests } = useActiveModules()
  const dashboard = useQuery(dashboardQuery())
  const { modules } = useTodayPlans()

  const figures = (dashboard.data?.figures ?? []).flatMap((row) => {
    const slot = figureSlotFor(manifests, row)
    return slot ? [{ row, slot }] : []
  })
  if (!dashboard.isPending && figures.length === 0 && modules.length === 0) return null

  return (
    <section aria-labelledby="dashboard-figures" className="flex flex-col gap-3">
      <h2 id="dashboard-figures" className="text-sm font-semibold text-dark-800">
        {t('figures.title')}
      </h2>
      {dashboard.isPending ? (
        <FigureSkeleton />
      ) : (
        <ul className="grid grid-cols-2 gap-3 lg:grid-cols-4 lg:gap-4">
          {figures.map(({ row, slot }) => (
            <Figure
              key={`${row.module ?? 'core'}-${row.kind}`}
              label={i18n.t(slot.labelKey)}
              count={row.count}
              severity={row.severity}
              link={routerLink(slot.link)}
            />
          ))}
          <PlansTodayFigure />
        </ul>
      )}
    </section>
  )
}

export default FigureRow
