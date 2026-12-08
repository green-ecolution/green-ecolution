import type { TargetRefDto } from '@green-ecolution/backend-client'
import { contributionsFor } from '../../../modules/objectContributions'
import { sortManifests } from '../../../modules/registry'
import { useActiveModules } from '../../../modules/useActiveModules'
import { isLoading, type ContributedStates } from './useContributedStates'

interface ContributedSensorLinesProps {
  target: TargetRefDto
  states?: ContributedStates
}

const ContributedSensorLines = ({ target, states }: ContributedSensorLinesProps) => {
  const { manifests } = useActiveModules()
  const activeKeys = new Set(manifests.map(({ key }) => key))
  const lines = contributionsFor(sortManifests(manifests), activeKeys, target).flatMap(
    ({ manifest, contribution: { SensorLine } }) => (SensorLine ? [{ manifest, SensorLine }] : []),
  )
  // The wrapper is part of the card's flex column gap, so it must not exist without a line.
  if (lines.length === 0) return null
  return (
    <div className="flex flex-wrap items-center gap-x-6 gap-y-1 text-sm text-dark-600">
      {lines.map(({ manifest, SensorLine }) => (
        <SensorLine
          key={manifest.key}
          state={states?.get(manifest.key)?.[target.id]}
          loading={isLoading(states, manifest.key, target.id)}
        />
      ))}
    </div>
  )
}

export default ContributedSensorLines
