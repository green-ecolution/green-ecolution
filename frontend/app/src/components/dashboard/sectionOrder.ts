export type SectionKey = 'setup' | 'figures' | 'mine' | 'attention' | 'map' | 'today'

/**
 * Own plans go on top. A driver without the right to edit plans gets no day
 * overview next to them; a planner keeps it. Full-width sections always come
 * before `attention`, `today` and `map`, which share the two-column grid.
 */
export function sectionOrder({
  hasOwnPlans,
  canPlan,
  isEmptyTenant,
}: {
  hasOwnPlans: boolean
  canPlan: boolean
  isEmptyTenant: boolean
}): SectionKey[] {
  const overview: SectionKey[] =
    hasOwnPlans && !canPlan
      ? ['figures', 'attention', 'map']
      : ['figures', 'attention', 'today', 'map']
  const sections: SectionKey[] = hasOwnPlans ? ['mine', ...overview] : overview
  return isEmptyTenant ? ['setup', ...sections] : sections
}
