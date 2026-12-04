import { useQuery } from '@tanstack/react-query'
import { Link } from '@tanstack/react-router'
import { useTranslation } from 'react-i18next'
import { AvatarStack, Badge, Button } from '@green-ecolution/ui'
import { PlanStatus } from '@green-ecolution/backend-client'
import { userQueries } from '@green-ecolution/module-kit/api/queries'
import type { User } from '@green-ecolution/module-kit/api/backendApi'
import { userInitials } from '@/components/plan/board/format'
import { usePlanStatusDetails } from '@/hooks/details/useDetailsForPlanStatus'
import { satisfies } from '@green-ecolution/module-kit/lib/auth/permissions'
import { useHasPermission } from '@green-ecolution/module-kit/lib/auth/useHasPermission'
import { usePermissions } from '@green-ecolution/module-kit/lib/auth/usePermissions'
import { planningManifests } from '@green-ecolution/module-kit/modules/planning'
import { useActiveModules } from '@green-ecolution/module-kit/modules/useActiveModules'
import { useTodayPlans, type TodayPlan } from './useTodayPlans'

const statusRank: Record<PlanStatus, number> = {
  [PlanStatus.Active]: 0,
  [PlanStatus.Planned]: 1,
  [PlanStatus.NotCompleted]: 2,
  [PlanStatus.Finished]: 3,
  [PlanStatus.Canceled]: 4,
}

const PlanRow = ({ plan, manifest, users }: TodayPlan & { users: User[] }) => {
  const { t, i18n } = useTranslation('dashboard')
  const status = usePlanStatusDetails()(plan.status)
  const assigned = users.filter(({ id }) => plan.userIds.includes(id))
  const vehicle = plan.trailer
    ? `${plan.transporter.numberPlate} | ${plan.trailer.numberPlate}`
    : plan.transporter.numberPlate
  const meta = [
    i18n.t(manifest.labelKey),
    vehicle,
    i18n.t(manifest.planning.stopCountKey, { count: plan.stops.length }),
  ].join(' · ')

  return (
    <li>
      <Link
        to="/plans/$planId"
        params={{ planId: plan.id }}
        className="flex min-h-11 items-center gap-4 rounded-xl border border-dark-100 bg-white px-4 py-3.5 transition-colors duration-quick ease-out hover:border-green-dark hover:bg-green-dark-50 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 motion-reduce:transition-none"
      >
        <span aria-hidden className="inline-flex shrink-0 text-dark-600">
          <manifest.icon className="size-5" />
        </span>
        <span className="flex min-w-0 flex-1 flex-col gap-0.5">
          <span className="truncate font-semibold text-dark">
            {plan.description || t('today.untitled')}
          </span>
          <span className="truncate text-sm text-dark-600">{meta}</span>
        </span>
        {assigned.length > 0 && (
          <>
            <AvatarStack
              items={assigned.map(userInitials)}
              size="sm"
              className="hidden shrink-0 sm:flex"
            />
            <span className="sr-only">
              {t('today.assigned', {
                names: assigned.map((user) => `${user.firstName} ${user.lastName}`).join(', '),
              })}
            </span>
          </>
        )}
        <Badge variant={status.color} className="shrink-0">
          {status.label}
        </Badge>
      </Link>
    </li>
  )
}

/** Today's plans across the planning modules; absent while the user can read none. */
const TodayPlans = () => {
  const { t } = useTranslation('dashboard')
  const { manifests } = useActiveModules()
  const permissions = usePermissions()
  const { modules, plans, isPending, isError } = useTodayPlans()
  const canReadUsers = useHasPermission(['user:read'])
  const { data: users } = useQuery({
    ...userQueries.list({ page: 1, perPage: 100 }),
    enabled: canReadUsers,
  })
  if (modules.length === 0) return null

  const creatable = planningManifests(manifests).find(({ planning }) =>
    satisfies(permissions, [`${planning.planResource}:create`]),
  )
  const sorted = [...plans].sort((a, b) => statusRank[a.plan.status] - statusRank[b.plan.status])

  return (
    <section aria-labelledby="dashboard-today" className="flex flex-col gap-3">
      <div className="flex items-center justify-between gap-3">
        <h2 id="dashboard-today" className="font-lato text-xl font-bold text-dark lg:text-2xl">
          {t('today.title')}
        </h2>
        {creatable && (
          <Button asChild variant="outline" className="h-11">
            <Link to="/plans/new" search={{ module: creatable.key }}>
              {t('today.create')}
            </Link>
          </Button>
        )}
      </div>
      {isPending ? (
        <div
          aria-hidden
          className="h-16 animate-pulse rounded-xl bg-dark-50 motion-reduce:animate-none"
        />
      ) : (
        <>
          {sorted.length > 0 && (
            <ul role="list" className="flex flex-col gap-2">
              {sorted.map(({ plan, manifest }) => (
                <PlanRow key={plan.id} plan={plan} manifest={manifest} users={users?.data ?? []} />
              ))}
            </ul>
          )}
          {isError ? (
            <p className="text-sm text-dark-600">{t('today.loadFailed')}</p>
          ) : (
            sorted.length === 0 && <p className="text-sm text-dark-600">{t('today.empty')}</p>
          )}
        </>
      )}
    </section>
  )
}

export default TodayPlans
