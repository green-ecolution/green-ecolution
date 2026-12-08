import type { ContributionEntry } from '../../../modules/objectContributions'
import type { ObjectColoring } from '../../../modules/types'
import type { MapLegendSection } from '../MapLegend'

/** Tasks with both a coloring and a bbox query are the choices; the stored one wins, else the first. */
export function chooseColoringEntry(
  entries: readonly ContributionEntry[],
  stored: string | undefined,
): { candidates: ContributionEntry[]; chosen: ContributionEntry | undefined } {
  const candidates = entries.filter(
    ({ contribution }) => contribution.coloring && contribution.statesInBbox,
  )
  const chosen = candidates.find(({ manifest }) => manifest.key === stored) ?? candidates[0]
  return { candidates, chosen }
}

export function coloringLegend(
  coloring: ObjectColoring,
  translate: (key: ObjectColoring['labelKey']) => string,
): MapLegendSection {
  return {
    heading: translate(coloring.labelKey),
    groups: coloring.coloring.groups.map((group) =>
      group.map(({ color, labelKey }) => ({ color, label: translate(labelKey) })),
    ),
  }
}
