import { useObjectContributions, type ObjectRef } from '../../../modules/objectContributions'
import type { ContributedStates } from './useContributedStates'

interface ContributedBadgesProps {
  object: ObjectRef
  states: ContributedStates
  id: string
}

const ContributedBadges = ({ object, states, id }: ContributedBadgesProps) => {
  const entries = useObjectContributions(object)
  return entries.map(({ manifest, contribution: { Badge } }) =>
    Badge ? (
      <Badge
        key={manifest.key}
        state={states.get(manifest.key)?.[id]}
        loading={states.loading?.has(manifest.key)}
      />
    ) : null,
  )
}

export default ContributedBadges
