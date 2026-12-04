import { useEffect, useState, useSyncExternalStore } from 'react'
import { useQuery } from '@tanstack/react-query'
import { dashboardQuery, userQueries } from '@green-ecolution/module-kit/api/queries'
import { readAuthBypass } from '@green-ecolution/module-kit/lib/auth/runtimeConfig'
import { DEMO_USER_ID } from '@green-ecolution/module-kit/lib/auth/scope/organizationScopeStore'
import { useSettingsHomeOrganizationId } from '@/lib/auth/scope/settingsOrganization'
import {
  announcements,
  celebrations,
  mandatoryKeys,
  memoryKey,
  readMemory,
  reconciled,
  setupPhase,
  subscribeMemory,
  writeMemory,
  type SetupMemory,
  type SetupPhase,
} from './setupMemory'
import { mandatorySteps, type SetupStep, type SetupStepKey } from './setupSteps'
import { useSetupSteps } from './useSetupSteps'

export interface SetupState {
  steps: SetupStep[]
  phase: SetupPhase
  /** The person closed the setup; nothing about it shows until a new step opens. */
  dismissed: boolean
  celebrations: SetupStepKey[]
  announcements: SetupStepKey[]
  markSeen(key: SetupStepKey): void
  markAnnounced(key: SetupStepKey): void
  dismiss(): void
  undoDismiss(): void
  /** Stores the finale as shown, so a reload while it shows ends it. */
  markFinaleShown(): void
  finish(): void
}

/** One mount's view of one organization's memory. */
interface Visit {
  key: string | undefined
  /**
   * The first memory this visit worked out: the stored one reconciled with the steps,
   * or the one a first visit creates. Unset while there is none.
   */
  baseline?: SetupMemory
  /** The finale showed during this visit; it stays until closed or the person leaves. */
  finale?: boolean
  /** The finale was closed by hand during this visit. */
  closed: boolean
}

/**
 * The memory a visit without one creates: for a setup that shows, and for an organization
 * that is already set up, so a module switched on later is announced there. `null` otherwise:
 * a step is open that the person may not do, or the state of one is unknown.
 */
function firstMemory(steps: readonly SetupStep[]): SetupMemory | null {
  const shows = setupPhase(null, steps) === 'setup'
  const setUp = mandatorySteps(steps).every(({ done, known }) => done && known)
  if (!shows && !setUp) return null
  return {
    seen: steps.filter(({ done, known }) => done && known).map(({ key }) => key),
    known: mandatoryKeys(steps),
    dismissed: false,
    finished: setUp,
  }
}

/**
 * The phase is judged against `seen` and `finished` of the visit's baseline, so
 * marking steps seen or storing the finale does not end it, while fresh totals
 * arriving after the cached ones still can.
 */
function phaseOfVisit(
  memory: SetupMemory | null,
  visit: Visit,
  steps: readonly SetupStep[],
): SetupPhase {
  if (memory === null) return setupPhase(null, steps)
  const baseline = visit.baseline ?? memory
  return setupPhase(
    {
      ...memory,
      seen: baseline.seen,
      finished: memory.finished && (visit.closed || baseline.finished),
    },
    steps,
  )
}

/**
 * True while a request the setup is worked out from has yet to answer. A failed one ends the
 * wait, so the page never stays empty because the setup cannot be known.
 */
export function useSetupLoading(): boolean {
  const bypass = readAuthBypass()
  const sources = [
    useQuery(dashboardQuery()),
    useQuery(userQueries.myOrganizations()),
    useQuery({ ...userQueries.me(), enabled: !bypass }),
  ]
  // A failed query that a newly mounted section fetches again is pending once more; the count stays.
  const failed = sources.some(({ errorUpdateCount }) => errorUpdateCount > 0)
  return !failed && sources.some(({ isLoading }) => isLoading)
}

/** `undefined` until the steps, the person and the organization are known. */
export function useSetupState(): SetupState | undefined {
  const steps = useSetupSteps()
  const orgId = useSettingsHomeOrganizationId()
  const bypass = readAuthBypass()
  const { data: me } = useQuery({ ...userQueries.me(), enabled: !bypass })
  const userId = bypass ? DEMO_USER_ID : me?.id
  const key = userId && orgId ? memoryKey(userId, orgId) : undefined

  const stored = useSyncExternalStore(subscribeMemory, () => (key ? readMemory(key) : null))
  const [visit, setVisit] = useState<Visit>({ key, closed: false })
  let current: Visit = visit.key === key ? visit : { key, closed: false }

  let memory: SetupMemory | null = null
  let phase: SetupPhase = 'hidden'
  if (steps) {
    memory = stored ? reconciled(stored, steps) : firstMemory(steps)
    if (memory && !current.baseline) current = { ...current, baseline: memory }
    // Closing the setup while the last celebration still runs hides it; "Rückgängig" brings it back.
    const kept = current.finale && !current.closed && !memory?.dismissed
    phase = kept ? 'finale' : phaseOfVisit(memory, current, steps)
    if (phase === 'finale' && !current.finale) current = { ...current, finale: true }
  }
  if (current !== visit) setVisit(current)

  useEffect(() => {
    if (key && memory && memory !== stored) writeMemory(key, memory)
  }, [key, memory, stored])

  if (!steps || !key) return undefined

  // Reads the stored memory again: a caller such as a toast action may hold the functions of an older render.
  const update = (change: (memory: SetupMemory) => SetupMemory) => {
    const latest = readMemory(key)
    const base = latest ? reconciled(latest, steps) : memory
    if (!base) return
    const next = change(base)
    if (next !== base) writeMemory(key, next)
  }

  return {
    steps,
    phase,
    dismissed: memory?.dismissed ?? false,
    celebrations: celebrations(memory, steps),
    announcements: announcements(memory, steps),
    markSeen: (stepKey) =>
      update((m) => (m.seen.includes(stepKey) ? m : { ...m, seen: [...m.seen, stepKey] })),
    markAnnounced: (stepKey) =>
      update((m) => (m.known.includes(stepKey) ? m : { ...m, known: [...m.known, stepKey] })),
    dismiss: () => update((m) => ({ ...m, dismissed: true, known: mandatoryKeys(steps) })),
    undoDismiss: () => update((m) => (m.dismissed ? { ...m, dismissed: false } : m)),
    markFinaleShown: () =>
      update((m) => (m.finished ? m : { ...m, finished: true, known: mandatoryKeys(steps) })),
    finish: () => {
      update((m) => ({ ...m, finished: true, known: mandatoryKeys(steps) }))
      setVisit({ ...current, closed: true })
    },
  }
}
