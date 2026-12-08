import { useMemo } from 'react'
import { useSuspenseQuery } from '@tanstack/react-query'
import { defineStopList } from '@green-ecolution/module-kit/components/planning/defineStopList'
import {
  useContributedStates,
  type ContributedStates,
} from '@green-ecolution/module-kit/components/general/objects/useContributedStates'
import { BIN_KIND, BINS, BinCard, binQueries } from '@green-ecolution/module-bins/public'
import type { BinResponse } from '@green-ecolution/backend-client'

interface StopListItem {
  bin: BinResponse
  states: ContributedStates
}

const object = { module: BINS, kind: BIN_KIND }

const useStopListItems = (stopIds: string[]): StopListItem[] => {
  const { data: bins } = useSuspenseQuery(binQueries.byIds(stopIds))
  const states = useContributedStates(
    object,
    bins.map(({ id }) => id),
  )
  return useMemo(() => bins.map((bin) => ({ bin, states })), [bins, states])
}

const BinStopList = defineStopList({
  useStops: useStopListItems,
  getKey: ({ bin }) => bin.id,
  Item: ({ item }) => <BinCard bin={item.bin} states={item.states} />,
  emptyMessage: 'waste:planning.stopList.emptyMessage',
})

export default BinStopList
