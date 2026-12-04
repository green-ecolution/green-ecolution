export type SectionKey = 'setup' | 'figures' | 'mine' | 'attention' | 'map' | 'today'

/**
 * Whoever has own plans gets them on top and no day overview; everyone else
 * starts with the figures. Full-width sections always come before
 * `attention`, `today` and `map`, which share the two-column grid.
 */
export function sectionOrder({
  hasOwnPlans,
  isEmptyTenant,
}: {
  hasOwnPlans: boolean
  isEmptyTenant: boolean
}): SectionKey[] {
  const sections: SectionKey[] = hasOwnPlans
    ? ['mine', 'figures', 'attention', 'map']
    : ['figures', 'attention', 'today', 'map']
  return isEmptyTenant ? ['setup', ...sections] : sections
}
