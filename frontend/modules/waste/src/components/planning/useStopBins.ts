import { useMemo } from 'react'
import { useSuspenseQuery } from '@tanstack/react-query'
import type { BinResponse, BinStateResponse } from '@green-ecolution/backend-client'
import { binQueries } from '@green-ecolution/module-bins/public'
import { useBinStates } from '../../api/states'

export interface StopBin {
  bin: BinResponse
  state?: BinStateResponse
  loading: boolean
}

/** The bins behind a plan's stops in stop order, each with its fill state once it arrived. */
export function useStopBins(stopIds: string[]): StopBin[] {
  const { data: bins } = useSuspenseQuery(binQueries.byIds(stopIds))
  const { states, loading } = useBinStates(bins.map(({ id }) => id))
  return useMemo(
    () => bins.map((bin) => ({ bin, state: states?.[bin.id], loading })),
    [bins, states, loading],
  )
}
