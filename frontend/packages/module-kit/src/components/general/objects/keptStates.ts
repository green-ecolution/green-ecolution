import { useState } from 'react'
import type { ContributedStates } from './useContributedStates'

function sameRecord(a: Record<string, unknown> | undefined, b: Record<string, unknown>): boolean {
  if (a === b) return true
  if (!a) return false
  const keys = Object.keys(a)
  return keys.length === Object.keys(b).length && keys.every((key) => a[key] === b[key])
}

/**
 * `useQueries` starts a fresh observer when the ids change, so the previous answer is lost with it.
 * A task still waiting then shows what it last settled on, and counts as not loading.
 */
export function useKeptStates(current: ContributedStates): ContributedStates {
  const [kept, setKept] = useState<Map<string, Record<string, unknown>>>(() => new Map())
  const settled = [...current].filter(([task]) => !current.loading?.has(task))
  if (settled.some(([task, data]) => !sameRecord(kept.get(task), data)))
    setKept(new Map([...kept, ...settled]))

  const states: ContributedStates = new Map(current)
  const loading = new Set(current.loading)
  for (const task of current.loading ?? []) {
    const previous = kept.get(task)
    if (!previous) continue
    states.set(task, previous)
    loading.delete(task)
  }
  states.loading = loading
  return states
}
