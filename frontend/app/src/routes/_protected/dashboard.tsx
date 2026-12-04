import { Fragment, lazy, Suspense, type ReactNode } from 'react'
import { useQuery } from '@tanstack/react-query'
import { createFileRoute } from '@tanstack/react-router'
import { dashboardQuery, planQueries } from '@green-ecolution/module-kit/api/queries'
import AttentionSection from '@/components/dashboard/AttentionList'
import DashboardHeader from '@/components/dashboard/DashboardHeader'
import FigureRow from '@/components/dashboard/FigureRow'
import MyAssignments from '@/components/dashboard/MyAssignments'
import SetupChecklist from '@/components/dashboard/setup/SetupChecklist'
import SetupPending from '@/components/dashboard/setup/SetupPending'
import {
  checklistVisible,
  setupPending,
  type SetupStep,
} from '@/components/dashboard/setup/setupSteps'
import TownPicture from '@/components/dashboard/setup/town/TownPicture'
import { useSetupSteps } from '@/components/dashboard/setup/useSetupSteps'
import { SectionBoundary } from '@/components/dashboard/SectionBoundary'
import SituationMap from '@/components/dashboard/SituationMap'
import TodayPlans from '@/components/dashboard/TodayPlans'
import { sectionOrder, type SectionKey } from '@/components/dashboard/sectionOrder'
import { useNow } from '@/components/dashboard/useNow'
import { satisfies } from '@green-ecolution/module-kit/lib/auth/permissions'
import { usePermissions } from '@green-ecolution/module-kit/lib/auth/usePermissions'
import { prefetch } from '@green-ecolution/module-kit/lib/router'
import { planningManifests } from '@green-ecolution/module-kit/modules/planning'
import { useActiveModules } from '@green-ecolution/module-kit/modules/useActiveModules'

export const Route = createFileRoute('/_protected/dashboard')({
  component: Dashboard,
  loader: ({ context: { queryClient } }) => {
    prefetch(queryClient, dashboardQuery(), 'dashboardQuery')
    prefetch(queryClient, planQueries.mine(new Date()), 'planQueries.mine')
  },
})

const SetupTown = lazy(() => import('@/components/dashboard/setup/town/SetupTown'))

const GRID_SECTIONS: ReadonlySet<SectionKey> = new Set(['attention', 'today', 'map'])

/** A failing step source must not blank the page: it falls back to the order without a checklist. */
function Dashboard() {
  return (
    <SectionBoundary fallback={<DashboardBody setup={undefined} />}>
      <SetupSource>{(setup) => <DashboardBody setup={setup} />}</SetupSource>
    </SectionBoundary>
  )
}

function SetupSource({ children }: { children: (setup: SetupStep[] | undefined) => ReactNode }) {
  return children(useSetupSteps())
}

function DashboardBody({ setup }: { setup: SetupStep[] | undefined }) {
  const today = useNow()
  const { manifests } = useActiveModules()
  const { data: allOwnPlans = [] } = useQuery(planQueries.mine(today))
  const permissions = usePermissions()
  const planningModules = planningManifests(manifests)
  const planning = new Set(planningModules.map(({ key }) => key))
  const ownPlans = allOwnPlans.filter(({ module }) => planning.has(module))
  const canPlan = planningModules.some(({ planning: { planResource } }) =>
    satisfies(permissions, [`${planResource}:update`]),
  )
  const dashboard = useQuery(dashboardQuery()).data
  const isEmptyTenant = setup !== undefined && checklistVisible(setup)
  const hasContent =
    ownPlans.length > 0 ||
    (dashboard?.attention.length ?? 0) > 0 ||
    (dashboard?.figures.some(({ count }) => count > 0) ?? false)
  const setupRunning = setup !== undefined && !isEmptyTenant && setupPending(setup) && !hasContent
  const order = sectionOrder({ hasOwnPlans: ownPlans.length > 0, canPlan, isEmptyTenant })

  const sections: Record<SectionKey, ReactNode> = {
    setup: setup && (
      <SectionBoundary fallback={null}>
        <SetupChecklist steps={setup}>
          {({ steps, activeStep, onActiveStepChange }) => (
            <SectionBoundary fallback={<TownPicture />}>
              <Suspense fallback={<TownPicture />}>
                <SetupTown steps={steps} hovered={activeStep} onHover={onActiveStepChange} />
              </Suspense>
            </SectionBoundary>
          )}
        </SetupChecklist>
      </SectionBoundary>
    ),
    figures: <FigureRow />,
    mine: <MyAssignments plans={ownPlans} />,
    attention: <AttentionSection />,
    today: <TodayPlans />,
    map: <SituationMap />,
  }
  const render = (keys: SectionKey[]) =>
    keys.map((key) => <Fragment key={key}>{sections[key]}</Fragment>)
  const fullWidth = order.filter((key) => !GRID_SECTIONS.has(key))
  const left = order.filter((key) => key !== 'map' && GRID_SECTIONS.has(key))

  return (
    <div className="container mt-6 flex flex-col gap-8 pb-12">
      <DashboardHeader />
      {setupRunning && <SetupPending />}
      {render(fullWidth)}
      <div className="grid items-start gap-8 lg:grid-cols-12">
        <div className="flex min-w-0 flex-col gap-8 lg:col-span-7">{render(left)}</div>
        <div className="min-w-0 lg:col-span-5">{order.includes('map') && sections.map}</div>
      </div>
    </div>
  )
}
