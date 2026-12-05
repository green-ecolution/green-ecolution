import { Fragment, lazy, Suspense, useEffect, useState, type ReactNode } from 'react'
import { useQuery } from '@tanstack/react-query'
import { createFileRoute } from '@tanstack/react-router'
import { useTranslation } from 'react-i18next'
import { dashboardQuery, planQueries } from '@green-ecolution/module-kit/api/queries'
import AttentionSection from '@/components/dashboard/AttentionList'
import DashboardHeader from '@/components/dashboard/DashboardHeader'
import FigureRow from '@/components/dashboard/FigureRow'
import MyAssignments from '@/components/dashboard/MyAssignments'
import SetupChecklist from '@/components/dashboard/setup/SetupChecklist'
import SetupFinale from '@/components/dashboard/setup/SetupFinale'
import { useSetupMessages } from '@/components/dashboard/setup/messageQueue'
import { SetupMessageCard } from '@/components/dashboard/setup/SetupMessages'
import SetupPending from '@/components/dashboard/setup/SetupPending'
import {
  checklistVisible,
  setupPending,
  type SetupStepKey,
} from '@/components/dashboard/setup/setupSteps'
import type { SetupTownProps } from '@/components/dashboard/setup/town/SetupTown'
import TownPicture from '@/components/dashboard/setup/town/TownPicture'
import {
  useSetupLoading,
  useSetupState,
  type SetupState,
} from '@/components/dashboard/setup/useSetupState'
import { SectionBoundary } from '@/components/dashboard/SectionBoundary'
import SituationMap from '@/components/dashboard/SituationMap'
import TodayPlans from '@/components/dashboard/TodayPlans'
import { sectionOrder, type SectionKey } from '@/components/dashboard/sectionOrder'
import { useNow } from '@/components/dashboard/useNow'
import { useTodayPlans } from '@/components/dashboard/useTodayPlans'
import createToast from '@green-ecolution/module-kit/hooks/createToast'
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

/** A failing setup source must not blank the page: it falls back to the order without a checklist. */
function Dashboard() {
  return (
    <SectionBoundary fallback={<DashboardBody setup={undefined} />}>
      <SetupSource>
        {(setup, loading) => <DashboardBody setup={setup} setupLoading={loading} />}
      </SetupSource>
    </SectionBoundary>
  )
}

function SetupSource({
  children,
}: {
  children: (setup: SetupState | undefined, loading: boolean) => ReactNode
}) {
  return children(useSetupState(), useSetupLoading())
}

interface DashboardBodyProps {
  /** Undefined means no setup: still loading, no organization, or its source failed. */
  setup: SetupState | undefined
  /** Its sources have yet to answer: the sections wait, so they do not flash before the setup. */
  setupLoading?: boolean
}

function DashboardBody({ setup, setupLoading = false }: DashboardBodyProps) {
  const { t } = useTranslation('dashboard')
  const showToast = createToast()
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
  const { plans: todayPlans } = useTodayPlans()
  const setupPhase = setup?.phase ?? 'hidden'
  const hasFigures = dashboard?.figures.some(({ count }) => count > 0) ?? false
  const hasAttention = (dashboard?.attention.length ?? 0) > 0
  const hasContent = ownPlans.length > 0 || hasAttention || hasFigures
  const setupRunning =
    setup !== undefined &&
    setupPhase === 'hidden' &&
    !setup.dismissed &&
    !checklistVisible(setup.steps) &&
    setupPending(setup.steps) &&
    !hasContent
  const filled = new Set<SectionKey>()
  if (hasFigures) filled.add('figures')
  if (hasAttention) filled.add('attention')
  if (ownPlans.length > 0) filled.add('mine')
  if (todayPlans.length > 0) filled.add('today')
  if (setup?.steps.some(({ module, done }) => module !== undefined && done)) filled.add('map')
  const order = sectionOrder({ hasOwnPlans: ownPlans.length > 0, canPlan, setupPhase, filled })

  // Closing the shown finale is final; the checklist's X, even during the last celebration, offers an undo.
  const closeSetup = () => {
    if (!setup) return
    setup.dismiss()
    showToast(t('setup.closed'), 'success', {
      action: { label: t('setup.undo'), onClick: () => setup.undoDismiss() },
    })
  }

  const sections: Record<SectionKey, ReactNode> = {
    setup: setup && (
      <SectionBoundary fallback={null}>
        <SetupSection setup={setup} onClose={closeSetup} onFinish={() => setup.finish()} />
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

  if (setup === undefined && setupLoading) {
    return (
      <div className="container mt-6 flex flex-col gap-8 pb-12">
        <DashboardHeader />
      </div>
    )
  }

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

/** The still scene once the town itself failed; the messages run there instead of waiting for it. */
function FailedTown({ message, onReady }: { message: ReactNode; onReady: () => void }) {
  useEffect(() => onReady(), [onReady])
  return (
    <div className="flex flex-col gap-4">
      <TownPicture />
      <div role="status">{message}</div>
    </div>
  )
}

interface SetupSectionProps {
  setup: SetupState
  onClose: () => void
  onFinish: () => void
}

/** The checklist with its town and messages, and once all is done and celebrated the finale. */
function SetupSection({ setup, onClose, onFinish }: SetupSectionProps) {
  const { t } = useTranslation('dashboard')
  const { current, pending, townSteps, onTownReady, end } = useSetupMessages(setup)
  // The step of the message the person ended with "Weiter" by keyboard: the focus moves on from it.
  const [handedOn, setHandedOn] = useState<SetupStepKey | null>(null)
  const message = current && (
    <SetupMessageCard
      key={`${current.kind}:${current.step.key}`}
      message={current}
      steps={setup.steps}
      takeFocus={handedOn !== null}
      onContinue={(handOff) => {
        setHandedOn(handOff ? current.step.key : null)
        end()
      }}
    />
  )
  const town = (
    props: Pick<SetupTownProps, 'steps' | 'sceneSteps' | 'hovered' | 'onHover'>,
  ): ReactNode => (
    <SectionBoundary fallback={<FailedTown message={message} onReady={onTownReady} />}>
      <Suspense fallback={<TownPicture />}>
        <SetupTown
          {...props}
          focus={current?.step.key ?? null}
          message={message}
          onReady={onTownReady}
        />
      </Suspense>
    </SectionBoundary>
  )

  const finale = setup.phase === 'finale' && !pending
  // Mounted with the checklist already: a live region inserted together with its text is not announced.
  const announcer = (
    <div role="status" className="sr-only">
      {finale && (
        <>
          <p>{t('setup.finale.title')}</p>
          <p>{t('setup.finale.text')}</p>
        </>
      )}
    </div>
  )

  if (finale) {
    return (
      <>
        {announcer}
        <SetupFinale
          onClose={onFinish}
          onShown={() => setup.markFinaleShown()}
          takeFocus={handedOn !== null}
        >
          {({ activeStep, onActiveStepChange }) =>
            town({
              steps: setup.steps,
              hovered: activeStep,
              onHover: onActiveStepChange,
            })
          }
        </SetupFinale>
      </>
    )
  }
  return (
    <>
      {announcer}
      <SetupChecklist
        steps={setup.steps}
        onClose={onClose}
        focusStep={current ? null : handedOn}
        onFocusTaken={() => setHandedOn(null)}
      >
        {({ activeStep, onActiveStepChange }) =>
          town({
            steps: setup.steps,
            sceneSteps: townSteps,
            hovered: activeStep,
            onHover: onActiveStepChange,
          })
        }
      </SetupChecklist>
    </>
  )
}
