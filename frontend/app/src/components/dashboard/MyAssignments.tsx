import { Link } from '@tanstack/react-router'
import { useTranslation } from 'react-i18next'
import { isToday, isTomorrow } from 'date-fns'
import { ChevronRight, Truck } from 'lucide-react'
import { Badge, Button } from '@green-ecolution/ui'
import type { PlanInListResponse } from '@green-ecolution/backend-client'
import { usePlanStatusDetails } from '@/hooks/details/useDetailsForPlanStatus'
import { planDay } from '@green-ecolution/module-kit/lib/calendarDay'
import { intlLocale } from '@green-ecolution/module-kit/lib/i18n/format'
import { formatAmount } from '@green-ecolution/module-kit/lib/utils'
import { capacityKindOf } from '@/modules/capacities'
import {
  planningManifests,
  type PlanningManifest,
} from '@green-ecolution/module-kit/modules/planning'
import { useActiveModules } from '@green-ecolution/module-kit/modules/useActiveModules'

interface OwnPlan {
  plan: PlanInListResponse
  manifest: PlanningManifest
  /** Parsed from the date part as a local day, so no time zone shifts it. */
  day: Date
}

const linkClasses =
  'focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2'

function useDayLabel(): (day: Date) => string {
  const { t, i18n } = useTranslation('dashboard')
  const format = new Intl.DateTimeFormat(intlLocale(i18n.language), {
    weekday: 'short',
    day: 'numeric',
    month: 'numeric',
  })
  return (day) => {
    if (isToday(day)) return t('mine.today')
    if (isTomorrow(day)) return t('mine.tomorrow')
    return format.format(day)
  }
}

const OwnPlanCard = ({ plan, manifest, day }: OwnPlan) => {
  const { t, i18n } = useTranslation('dashboard')
  const dayLabel = useDayLabel()
  const status = usePlanStatusDetails()(plan.status)
  const capacity = capacityKindOf(manifest.planning.capacityKind)
  const work = [
    i18n.t(manifest.labelKey),
    i18n.t(manifest.planning.stopCountKey, { count: plan.stops.length }),
    capacity ? `${formatAmount(plan.totalDemand)} ${i18n.t(capacity.texts.unit)}` : undefined,
  ]
    .filter(Boolean)
    .join(' · ')
  const vehicle = plan.trailer
    ? `${plan.transporter.numberPlate} | ${plan.trailer.numberPlate}`
    : plan.transporter.numberPlate

  return (
    <article className="flex flex-col gap-3.5 rounded-2xl border border-dark-100 bg-white p-4 shadow-cards lg:p-5">
      <div className="flex items-center justify-between gap-2">
        <span className="text-sm font-semibold text-green-dark">{dayLabel(day)}</span>
        <Badge variant={status.color}>{status.label}</Badge>
      </div>
      <h3 className="font-lato text-xl font-bold leading-tight text-dark lg:text-2xl">
        {plan.description || t('today.untitled')}
      </h3>
      <ul className="flex flex-col gap-2 text-sm text-dark-700">
        <li className="flex items-center gap-2.5">
          <span aria-hidden className="inline-flex text-dark-500">
            <manifest.icon className="size-4.5" />
          </span>
          {work}
        </li>
        <li className="flex items-center gap-2.5">
          <Truck aria-hidden className="size-4.5 text-dark-500" />
          {vehicle}
        </li>
      </ul>
      <Button asChild size="lg" className="w-full">
        <Link to="/plans/$planId" params={{ planId: plan.id }}>
          {t('mine.open')}
        </Link>
      </Button>
    </article>
  )
}

const UpcomingPlan = ({ plan, manifest, day }: OwnPlan) => {
  const { t, i18n } = useTranslation('dashboard')
  const dayLabel = useDayLabel()
  return (
    <li>
      <Link
        to="/plans/$planId"
        params={{ planId: plan.id }}
        className={`flex min-h-11 items-center gap-3 rounded-xl border border-dark-100 bg-white px-3.5 py-2.5 transition-colors duration-quick ease-out hover:border-green-dark hover:bg-green-dark-50 motion-reduce:transition-none ${linkClasses}`}
      >
        <span className="w-16 shrink-0 text-sm font-semibold text-dark">{dayLabel(day)}</span>
        <span className="flex min-w-0 flex-1 flex-col">
          <span className="truncate text-sm font-semibold text-dark">
            {plan.description || t('today.untitled')}
          </span>
          <span className="truncate text-xs text-dark-600">
            {[
              i18n.t(manifest.labelKey),
              i18n.t(manifest.planning.stopCountKey, { count: plan.stops.length }),
            ].join(' · ')}
          </span>
        </span>
        <ChevronRight aria-hidden className="size-4 shrink-0 text-dark-500" />
      </Link>
    </li>
  )
}

/** Today's own plans as cards, else the nearest one; starting a plan stays on its detail page. */
const MyAssignments = ({ plans }: { plans: readonly PlanInListResponse[] }) => {
  const { t } = useTranslation('dashboard')
  const { manifests } = useActiveModules()
  const planning = planningManifests(manifests)
  const own = plans.flatMap((plan): OwnPlan[] => {
    const manifest = planning.find(({ key }) => key === plan.module)
    return manifest ? [{ plan, manifest, day: planDay(plan.date) }] : []
  })
  if (own.length === 0) return null

  const today = own.filter(({ day }) => isToday(day))
  const featured = today.length > 0 ? today : own.slice(0, 1)
  const upcoming = own.filter((entry) => !featured.includes(entry))

  return (
    <section aria-labelledby="dashboard-mine" className="flex flex-col gap-3">
      <h2 id="dashboard-mine" className="font-lato text-xl font-bold text-dark lg:text-2xl">
        {t('mine.title')}
      </h2>
      <div className="grid gap-4 lg:grid-cols-12 lg:gap-8">
        <div className="flex flex-col gap-3 lg:col-span-7">
          {featured.map((entry) => (
            <OwnPlanCard key={entry.plan.id} {...entry} />
          ))}
        </div>
        {upcoming.length > 0 && (
          <div className="flex flex-col gap-2 lg:col-span-5">
            <h3 className="text-sm font-semibold text-dark-800">{t('mine.nextDays')}</h3>
            <ul role="list" className="flex flex-col gap-2">
              {upcoming.map((entry) => (
                <UpcomingPlan key={entry.plan.id} {...entry} />
              ))}
            </ul>
          </div>
        )}
      </div>
    </section>
  )
}

export default MyAssignments
