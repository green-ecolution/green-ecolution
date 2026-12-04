import type { SelectedTarget } from '@green-ecolution/module-kit/modules/types'
import { binTarget } from '../../lib/targets'

export const binSelection = (bin: { id: string; number: string }): SelectedTarget => ({
  target: binTarget(bin.id),
  label: bin.number,
})
