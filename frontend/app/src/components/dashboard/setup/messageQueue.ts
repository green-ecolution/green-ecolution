import { useState } from 'react'
import type { SetupStep, SetupStepKey } from './setupSteps'
import type { SetupState } from './useSetupState'

export const MESSAGE_SECONDS = 5

export interface SetupMessage {
  kind: 'announce' | 'celebrate'
  step: SetupStep
}

type MessageSource = Pick<SetupState, 'phase' | 'steps' | 'announcements' | 'celebrations'>

/** Announcements first, then celebrations, in list order; none while the setup is hidden. */
export function pendingMessages(setup: MessageSource): SetupMessage[] {
  if (setup.phase === 'hidden') return []
  const of = (kind: SetupMessage['kind'], keys: readonly SetupStepKey[]) =>
    keys.flatMap((key) => {
      const step = setup.steps.find((candidate) => candidate.key === key)
      return step ? [{ kind, step }] : []
    })
  return [...of('announce', setup.announcements), ...of('celebrate', setup.celebrations)]
}

/**
 * The steps as the town shows them: a step still waiting for its message stands open,
 * so its piece rises while the camera is on it, not before.
 */
export function townStepsOf(
  steps: readonly SetupStep[],
  pending: readonly SetupMessage[],
  current: SetupMessage | null,
): readonly SetupStep[] {
  const held = new Set(pending.map(({ step }) => step.key))
  if (current?.kind === 'celebrate') held.delete(current.step.key)
  if (held.size === 0) return steps
  return steps.map((step) => (step.done && held.has(step.key) ? { ...step, done: false } : step))
}

/**
 * Runs the messages one at a time once the town is ready, so it first shows every
 * waiting piece unbuilt.
 */
export function useSetupMessages(setup: SetupState) {
  const [townReady, setTownReady] = useState(false)
  const pending = pendingMessages(setup)
  const current = townReady ? (pending[0] ?? null) : null
  return {
    current,
    pending: pending.length > 0,
    townSteps: townStepsOf(setup.steps, pending, current),
    onTownReady: () => setTownReady(true),
    end: () => {
      if (current?.kind === 'announce') setup.markAnnounced(current.step.key)
      else if (current) setup.markSeen(current.step.key)
    },
  }
}
