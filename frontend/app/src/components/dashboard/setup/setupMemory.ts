import { checklistVisible, mandatorySteps, setupPending } from './setupSteps'
import type { SetupStep, SetupStepKey } from './setupSteps'

/** What the browser remembers about one person's setup in one organization. */
export interface SetupMemory {
  /** Steps this person has already seen done; a step that opens again keeps its key. */
  seen: string[]
  /**
   * Mandatory steps the person knows of: set on the first visit (a setup that shows or an
   * organization already set up), when closing or finishing, and extended by an announcement.
   */
  known: string[]
  dismissed: boolean
  finished: boolean
}

export type SetupPhase = 'hidden' | 'setup' | 'finale'

export const memoryKey = (userId: string, orgId: string) => `ge.setupTown.${userId}.${orgId}`

// A memory the storage refused stays here, so closing the setup holds until the page reloads.
const unsaved = new Map<string, string>()
// Same raw entry, same object: `readMemory` serves as a `useSyncExternalStore` snapshot.
const parsed = new Map<string, { raw: string | null; memory: SetupMemory | null }>()
const listeners = new Set<() => void>()

const isStringList = (value: unknown): value is string[] =>
  Array.isArray(value) && value.every((item) => typeof item === 'string')

function parseMemory(raw: string | null): SetupMemory | null {
  if (raw === null) return null
  try {
    const value: unknown = JSON.parse(raw)
    if (typeof value !== 'object' || value === null) return null
    const { seen, known, dismissed, finished } = value as Record<string, unknown>
    if (!isStringList(seen) || !isStringList(known)) return null
    if (typeof dismissed !== 'boolean' || typeof finished !== 'boolean') return null
    return { seen, known, dismissed, finished }
  } catch {
    return null
  }
}

function readRaw(key: string): string | null {
  const pending = unsaved.get(key)
  if (pending !== undefined) return pending
  try {
    return localStorage.getItem(key)
  } catch {
    return null
  }
}

/** `null` when there is no memory or it cannot be read. */
export function readMemory(key: string): SetupMemory | null {
  const raw = readRaw(key)
  const cached = parsed.get(key)
  if (cached?.raw === raw) return cached.memory
  const memory = parseMemory(raw)
  parsed.set(key, { raw, memory })
  return memory
}

export function writeMemory(key: string, memory: SetupMemory): void {
  const raw = JSON.stringify(memory)
  try {
    localStorage.setItem(key, raw)
    unsaved.delete(key)
  } catch {
    unsaved.set(key, raw)
  }
  listeners.forEach((listener) => listener())
}

/** Drops what the module holds between reads, so one test's memory cannot leak into the next. */
export function resetMemoryCache(): void {
  unsaved.clear()
  parsed.clear()
}

export function subscribeMemory(listener: () => void): () => void {
  listeners.add(listener)
  return () => listeners.delete(listener)
}

const isDone = ({ done, known }: SetupStep) => done && known

export const mandatoryKeys = (steps: readonly SetupStep[]): SetupStepKey[] =>
  mandatorySteps(steps).map(({ key }) => key)

/** Reopens a closed or finished setup when a mandatory step with a key outside `known` is open. */
export function reconciled(memory: SetupMemory, steps: readonly SetupStep[]): SetupMemory {
  if (!memory.dismissed && !memory.finished) return memory
  const newlyOpen = mandatorySteps(steps).some(
    (step) => step.known && !step.done && !memory.known.includes(step.key),
  )
  return newlyOpen ? { ...memory, dismissed: false, finished: false } : memory
}

export function setupPhase(memory: SetupMemory | null, steps: readonly SetupStep[]): SetupPhase {
  if (memory?.dismissed || memory?.finished) return 'hidden'
  if (setupPending(steps) && (checklistVisible(steps) || memory !== null)) return 'setup'
  if (memory === null) return 'hidden'
  const mandatory = mandatorySteps(steps)
  const allDone = mandatory.every(isDone)
  const seenBefore = mandatory.every(({ key }) => memory.seen.includes(key))
  return allDone && !seenBefore ? 'finale' : 'hidden'
}

export function celebrations(
  memory: SetupMemory | null,
  steps: readonly SetupStep[],
): SetupStepKey[] {
  if (memory === null) return []
  return steps
    .filter((step) => isDone(step) && !memory.seen.includes(step.key))
    .map(({ key }) => key)
}

export function announcements(
  memory: SetupMemory | null,
  steps: readonly SetupStep[],
): SetupStepKey[] {
  if (memory === null || memory.known.length === 0) return []
  return steps
    .filter((step) => step.module !== undefined && !memory.known.includes(step.key))
    .map(({ key }) => key)
}
