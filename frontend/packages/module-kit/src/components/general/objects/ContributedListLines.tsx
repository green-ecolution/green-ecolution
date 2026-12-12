import { useObjectContributions, type ObjectRef } from '../../../modules/objectContributions'
import { isLoading, type ContributedStates } from './useContributedStates'

interface ContributedListLinesProps {
  object: ObjectRef
  states: ContributedStates
  id: string
}

const ContributedListLines = ({ object, states, id }: ContributedListLinesProps) => {
  const entries = useObjectContributions(object)
  return entries.map(({ manifest, contribution: { ListLine } }) =>
    ListLine ? (
      <ListLine
        key={manifest.key}
        state={states.get(manifest.key)?.[id]}
        loading={isLoading(states, manifest.key, id)}
      />
    ) : null,
  )
}

export default ContributedListLines
