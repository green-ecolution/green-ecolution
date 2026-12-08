import type { TargetRefDto } from '@green-ecolution/backend-client'
import { contributionsFor } from '../../../modules/objectContributions'
import { sortManifests } from '../../../modules/registry'
import { useActiveModules } from '../../../modules/useActiveModules'
import type { ContributedStates } from './useContributedStates'

interface ContributedSensorLinesProps {
  target: TargetRefDto
  states?: ContributedStates
}

const ContributedSensorLines = ({ target, states }: ContributedSensorLinesProps) => {
  const { manifests } = useActiveModules()
  const activeKeys = new Set(manifests.map(({ key }) => key))
  return contributionsFor(sortManifests(manifests), activeKeys, target).map(
    ({ manifest, contribution: { SensorLine } }) =>
      SensorLine ? (
        <SensorLine key={manifest.key} state={states?.get(manifest.key)?.[target.id]} />
      ) : null,
  )
}

export default ContributedSensorLines
