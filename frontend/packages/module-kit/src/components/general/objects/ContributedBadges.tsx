import { useObjectContributions, type ObjectRef } from '../../../modules/objectContributions'
import { isLoading, type ContributedStates } from './useContributedStates'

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
        loading={isLoading(states, manifest.key, id)}
      />
    ) : null,
  )
}

export default ContributedBadges
