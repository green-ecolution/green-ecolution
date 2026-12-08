import { describe, it, expect } from 'vitest'
import { OBJECT_IDS_MAX } from '@green-ecolution/module-kit/components/general/objects/useContributedStates'
import { IDS_PER_REQUEST } from './states'

describe('waste states requests', () => {
  it('keeps its id batch size equal to the kit batch size', () => {
    expect(IDS_PER_REQUEST).toBe(OBJECT_IDS_MAX)
  })
})
