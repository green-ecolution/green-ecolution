import { useEffect, useState, useSyncExternalStore } from 'react'
import { useQuery } from '@tanstack/react-query'
import { userQueries } from '@green-ecolution/module-kit/api/queries'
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
import type { SetupStep, SetupStepKey } from './setupSteps'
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
  finish(): void
}

/** One mount's view of one organization's memory. */
interface Visit {
  key: string | undefined
  /** The memory as it was when this visit began. */
  asRead: SetupMemory | null
  /** The finale was closed by hand during this visit. */
  closed: boolean
}

const firstMemory = (steps: readonly SetupStep[]): SetupMemory => ({
  seen: steps.filter(({ done, known }) => done && known).map(({ key }) => key),
  known: mandatoryKeys(steps),
  dismissed: false,
  finished: false,
})

/**
 * The phase is judged against `seen` and `finished` as they were when the visit
 * began, so marking steps seen or storing the finale does not end it, while
 * fresh totals arriving after the cached ones still can.
 */
function phaseOfVisit(
  memory: SetupMemory | null,
  visit: Visit,
  steps: readonly SetupStep[],
): SetupPhase {
  if (memory === null) return setupPhase(null, steps)
  const finishedBefore = visit.closed || (visit.asRead?.finished ?? false)
  return setupPhase(
    {
      ...memory,
      seen: visit.asRead?.seen ?? memory.seen,
      finished: memory.finished && finishedBefore,
    },
    steps,
  )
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
  const [visit, setVisit] = useState<Visit>({ key, asRead: stored, closed: false })
  const current: Visit = visit.key === key ? visit : { key, asRead: stored, closed: false }
  if (current !== visit) setVisit(current)

  let memory: SetupMemory | null = null
  let phase: SetupPhase = 'hidden'
  if (steps) {
    memory = stored ? reconciled(stored, steps) : null
    if (memory === null && setupPhase(null, steps) === 'setup') memory = firstMemory(steps)
    phase = phaseOfVisit(memory, current, steps)
    if (phase === 'finale' && memory && !memory.finished) {
      memory = { ...memory, finished: true, known: mandatoryKeys(steps) }
    }
  }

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
    finish: () => {
      update((m) => ({ ...m, finished: true, known: mandatoryKeys(steps) }))
      setVisit({ ...current, closed: true })
    },
  }
}
