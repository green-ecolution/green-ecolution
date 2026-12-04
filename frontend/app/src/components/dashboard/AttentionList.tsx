import { useQuery } from '@tanstack/react-query'
import { Link } from '@tanstack/react-router'
import { useTranslation } from 'react-i18next'
import { ChevronRight } from 'lucide-react'
import { Badge, cn, type BadgeProps } from '@green-ecolution/ui'
import type { DashboardAttentionResponse, SeverityResponse } from '@green-ecolution/backend-client'
import { dashboardQuery, userQueries } from '@green-ecolution/module-kit/api/queries'
import { isAncestorOrSelf } from '@green-ecolution/module-kit/lib/auth/scope/effectiveRoles'
import { useOrganizationScope } from '@green-ecolution/module-kit/lib/auth/scope/organizationScopeStore'
import { attentionSlotFor, attentionTargetId } from '@green-ecolution/module-kit/modules/dashboard'
import type {
  AttentionSlot,
  I18nKey,
  ModuleManifest,
} from '@green-ecolution/module-kit/modules/types'
import { useActiveModules } from '@green-ecolution/module-kit/modules/useActiveModules'
import { routerLink } from './routerLink'

const severityStyle: Record<
  SeverityResponse,
  { dot: string; badge: BadgeProps['variant']; word: `severity.${SeverityResponse}` }
> = {
  critical: { dot: 'bg-red', badge: 'outline-red', word: 'severity.critical' },
  warning: { dot: 'bg-yellow', badge: 'outline-yellow', word: 'severity.warning' },
}

const stateWord = (
  translate: (key: I18nKey) => string,
  stateKey: AttentionSlot['stateKey'],
  severity: SeverityResponse,
): string | undefined => {
  const key = typeof stateKey === 'object' ? stateKey[severity] : stateKey
  return key ? translate(key) : undefined
}

interface AttentionListProps {
  rows: readonly DashboardAttentionResponse[]
  manifests: readonly ModuleManifest[]
  /** Set only while the caller sees more than one organization. */
  organizationName?: (organizationId: string) => string | undefined
}

export const AttentionList = ({ rows, manifests, organizationName }: AttentionListProps) => {
  const { t, i18n } = useTranslation('dashboard')
  const items = rows.flatMap((row) => {
    const slot = attentionSlotFor(manifests, row)
    const targetId = attentionTargetId(row)
    return slot && targetId ? [{ row, slot, targetId }] : []
  })
  if (items.length === 0) return null

  return (
    <section aria-labelledby="dashboard-attention" className="flex flex-col gap-3">
      <div className="flex items-baseline justify-between gap-3">
        <h2 id="dashboard-attention" className="font-lato text-xl font-bold text-dark lg:text-2xl">
          {t('attention.title')}
        </h2>
        <span className="text-sm text-dark-600">{t('attention.hint')}</span>
      </div>
      <ul role="list" className="flex flex-col gap-2">
        {items.map(({ row, slot, targetId }) => {
          const style = severityStyle[row.severity]
          const where = [i18n.t(slot.kindLabelKey), organizationName?.(row.organizationId)]
            .filter(Boolean)
            .join(' · ')
          return (
            <li key={`${row.module ?? 'core'}-${row.reasonCode}-${targetId}`}>
              <Link
                {...routerLink(slot.link(targetId))}
                className="group flex min-h-11 flex-wrap items-center gap-x-3.5 gap-y-1 rounded-xl border border-dark-100 bg-white px-4 py-3 transition-colors duration-quick ease-out hover:border-green-dark hover:bg-green-dark-50 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 motion-reduce:transition-none"
              >
                <span aria-hidden className="inline-flex shrink-0 text-dark-600 [&>svg]:size-5">
                  <slot.icon className="size-5" />
                </span>
                <span className="flex min-w-0 flex-1 flex-col gap-0.5">
                  <span className="truncate font-semibold text-dark">
                    {slot.titleKey ? i18n.t(slot.titleKey, { label: row.label }) : row.label}
                  </span>
                  <span className="truncate text-sm text-dark-600">{where}</span>
                </span>
                <span className="order-last basis-full pl-8.5 text-sm text-dark-700 md:order-none md:basis-auto md:pl-0 md:text-right">
                  {i18n.t(
                    slot.reasonKey,
                    slot.reasonOptions?.(row.reasonValues) ?? row.reasonValues,
                  )}
                </span>
                <Badge variant={style.badge} className="shrink-0 gap-1.5">
                  <span aria-hidden="true" className={cn('size-2 rounded-full', style.dot)} />
                  {stateWord((key) => i18n.t(key), slot.stateKey, row.severity) ?? t(style.word)}
                </Badge>
                <ChevronRight
                  aria-hidden
                  className="hidden size-4 shrink-0 text-dark-500 transition-transform duration-quick group-hover:translate-x-0.5 motion-reduce:transition-none sm:block"
                />
              </Link>
            </li>
          )
        })}
      </ul>
    </section>
  )
}

/** Names of the organizations the caller sees under the scope, or nothing while that is only one. */
function useOrganizationName(): ((organizationId: string) => string | undefined) | undefined {
  const scope = useOrganizationScope()
  const { data: reachable = [] } = useQuery(userQueries.myOrganizations())
  const parentOf = new Map(reachable.map((org) => [org.id, org.parentId]))
  const visible = scope
    ? reachable.filter((org) => isAncestorOrSelf(scope, org.id, parentOf))
    : reachable
  if (visible.length < 2) return undefined

  const names = new Map(visible.map((org) => [org.id, org.name]))
  return (organizationId) => names.get(organizationId)
}

/** Hidden when the dashboard fails; the rest of the page does not wait for it. */
const AttentionSection = () => {
  const { manifests } = useActiveModules()
  const { data, isPending } = useQuery(dashboardQuery())
  const organizationName = useOrganizationName()
  if (isPending) {
    return (
      <div aria-hidden className="flex flex-col gap-2">
        {[0, 1, 2].map((index) => (
          <div
            key={index}
            className="h-16 animate-pulse rounded-xl bg-dark-50 motion-reduce:animate-none"
          />
        ))}
      </div>
    )
  }
  if (!data) return null
  return (
    <AttentionList
      rows={data.attention}
      manifests={manifests}
      organizationName={organizationName}
    />
  )
}

export default AttentionSection
