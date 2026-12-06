import type { ExpressionSpecification } from 'maplibre-gl'
import type { I18nKey } from '../../modules/types'

export interface MapColoringEntry {
  value: string
  color: string
  labelKey: I18nKey
}

/** How a point layer colors its points by one feature property; `groups` are the legend's sections. */
export interface MapColoring {
  property: string
  fallback: string
  groups: MapColoringEntry[][]
}

export const colorExpression = ({
  property,
  fallback,
  groups,
}: MapColoring): ExpressionSpecification => {
  const [first, ...rest] = groups.flat()
  // maplibre rejects a `match` without a branch.
  if (!first) return ['to-color', fallback]
  const branches = rest.flatMap(({ value, color }) => [value, color])
  return ['match', ['get', property], first.value, first.color, ...branches, fallback]
}
