import { useObjectContributions, type ObjectRef } from '../../../modules/objectContributions'
import type { ContributedStates } from './useContributedStates'

interface ContributedPickerLinesProps {
  object: ObjectRef
  states: ContributedStates
  id: string
}

const ContributedPickerLines = ({ object, states, id }: ContributedPickerLinesProps) => {
  const entries = useObjectContributions(object)
  return entries.map(({ manifest, contribution: { PickerLine } }) =>
    PickerLine ? (
      <PickerLine
        key={manifest.key}
        state={states.get(manifest.key)?.[id]}
        loading={states.loading?.has(manifest.key)}
      />
    ) : null,
  )
}

export default ContributedPickerLines
