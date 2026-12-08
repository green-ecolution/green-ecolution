import { useCallback } from 'react'
import { useQuery, type UseQueryOptions } from '@tanstack/react-query'
import { useTranslation } from 'react-i18next'
import { useObjectContributions, type ObjectRef } from '../../../modules/objectContributions'
import useMapViewStore from '../../../store/mapViewStore'
import type { MapColoring } from '../coloring'
import type { MapLegendSection } from '../MapLegend'
import type { MapPoint } from '../layers/usePointLayer'

export interface ColoringChoiceEntry {
  key: string
  label: string
}

export interface ContributedColoring {
  coloring: MapColoring
  decorate: (points: MapPoint[]) => MapPoint[]
  legend: MapLegendSection | undefined
  choices: ColoringChoiceEntry[]
  choice: string | undefined
  choose: (key: string) => void
}

const NO_STATES: UseQueryOptions<Record<string, unknown>> = {
  queryKey: ['objectColoring', 'none'],
  enabled: false,
}

/**
 * Colors an object kind's points by the state of one task that builds on it.
 * Only tasks with both a coloring and a bbox query are choices; without any,
 * `fallback` (the inventory's own coloring) applies.
 */
export function useContributedColoring(
  object: ObjectRef,
  bbox: string | undefined,
  fallback: MapColoring,
): ContributedColoring {
  const { i18n } = useTranslation('common')
  const entries = useObjectContributions(object)
  const objectKey = `${object.module}.${object.kind}`
  const stored = useMapViewStore((state) => state.coloringChoices[objectKey])
  const setChoice = useMapViewStore((state) => state.setColoringChoice)

  const candidates = entries.filter(
    ({ contribution }) => contribution.coloring && contribution.statesInBbox,
  )
  const chosen = candidates.find(({ manifest }) => manifest.key === stored) ?? candidates[0]
  const objectColoring = chosen?.contribution.coloring
  const statesInBbox = chosen?.contribution.statesInBbox

  const taskKey = chosen?.manifest.key
  const options = statesInBbox && bbox ? statesInBbox(bbox) : NO_STATES
  const { data: states } = useQuery({
    ...options,
    // The module's key stays the prefix so invalidating the task refetches; the suffix keeps a task switch from reusing states.
    queryKey: [...options.queryKey, { coloringTask: taskKey }],
    placeholderData: (previous, previousQuery) => {
      const suffix = previousQuery?.queryKey[previousQuery.queryKey.length - 1] as
        { coloringTask?: string } | undefined
      return suffix?.coloringTask === taskKey ? previous : undefined
    },
  })

  const choose = useCallback((key: string) => setChoice(objectKey, key), [setChoice, objectKey])

  const choices = candidates.map(({ manifest, contribution }) => ({
    key: manifest.key,
    label: i18n.t(contribution.coloring?.labelKey ?? manifest.labelKey),
  }))
  const decorate = (points: MapPoint[]): MapPoint[] => {
    if (!objectColoring) return points
    const property = objectColoring.coloring.property
    return points.map((point) => ({
      ...point,
      properties: { ...point.properties, [property]: objectColoring.toValue(states?.[point.id]) },
    }))
  }

  const legend: MapLegendSection | undefined = objectColoring && {
    heading: i18n.t(objectColoring.labelKey),
    groups: objectColoring.coloring.groups.map((group) =>
      group.map(({ color, labelKey }) => ({ color, label: i18n.t(labelKey) })),
    ),
  }

  return {
    coloring: objectColoring?.coloring ?? fallback,
    decorate,
    legend,
    choices,
    choice: chosen?.manifest.key,
    choose,
  }
}
