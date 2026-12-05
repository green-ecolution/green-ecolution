import type { SetupPhase } from './setup/setupMemory'

export type SectionKey = 'setup' | 'figures' | 'mine' | 'attention' | 'map' | 'today'

/**
 * Own plans go on top. A driver without the right to edit plans gets no day
 * overview next to them; a planner keeps it. Full-width sections always come
 * before `attention`, `today` and `map`, which share the two-column grid.
 * While the setup is up it leads, and only sections with content follow it.
 */
export function sectionOrder({
  hasOwnPlans,
  canPlan,
  setupPhase,
  filled,
}: {
  hasOwnPlans: boolean
  canPlan: boolean
  setupPhase: SetupPhase
  /** Sections that have something to show; only read while the setup is up. */
  filled: ReadonlySet<SectionKey>
}): SectionKey[] {
  const overview: SectionKey[] =
    hasOwnPlans && !canPlan
      ? ['figures', 'attention', 'map']
      : ['figures', 'attention', 'today', 'map']
  const sections: SectionKey[] = hasOwnPlans ? ['mine', ...overview] : overview
  if (setupPhase === 'hidden') return sections
  return ['setup', ...sections.filter((key) => filled.has(key))]
}
