import { useObjectContributions, type ObjectRef } from '../../../modules/objectContributions'
import { isLoading, useContributedStates } from './useContributedStates'

interface ContributedDetailSectionsProps {
  object: ObjectRef
  id: string
}

const ContributedDetailSections = ({ object, id }: ContributedDetailSectionsProps) => {
  const entries = useObjectContributions(object)
  const states = useContributedStates(object, [id])
  return entries.map(({ manifest, contribution: { DetailSection } }) =>
    DetailSection ? (
      <DetailSection
        key={manifest.key}
        id={id}
        state={states.get(manifest.key)?.[id]}
        loading={isLoading(states, manifest.key, id)}
      />
    ) : null,
  )
}

export default ContributedDetailSections
