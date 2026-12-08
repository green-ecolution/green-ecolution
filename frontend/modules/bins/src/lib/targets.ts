import type { TargetRefDto } from '@green-ecolution/backend-client'

export const BINS = 'bins'
export const BIN_KIND = 'bin'

export const binTarget = (binId: string): TargetRefDto => ({
  module: BINS,
  kind: BIN_KIND,
  id: binId,
})

export const isBinTarget = (target?: TargetRefDto | null): target is TargetRefDto =>
  target?.module === BINS && target.kind === BIN_KIND
