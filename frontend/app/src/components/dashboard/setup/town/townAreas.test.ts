import { describe, expect, it } from 'vitest'
import { getI18n } from '@green-ecolution/module-kit/lib/i18n/instance'
import { setupSteps } from '../setupSteps'
import { townAreas } from './townAreas'

const allSteps = setupSteps({
  orgId: 'org-1',
  activeModules: 0,
  totals: [],
  manifests: [],
  can: () => true,
})

describe('townAreas', () => {
  it('every setup step has a town area', () => {
    const i18n = getI18n()
    for (const { key } of allSteps) {
      const area = townAreas[key]
      expect(area, key).toBeDefined()
      expect(i18n.exists(area.placeKey), area.placeKey).toBe(true)
      expect(i18n.exists(area.textKey), area.textKey).toBe(true)
    }
    expect(Object.keys(townAreas).sort()).toEqual(allSteps.map(({ key }) => key).sort())
  })

  it('places every marker anchor inside its own area', () => {
    for (const [key, { anchor, rect }] of Object.entries(townAreas)) {
      const [x, , z] = anchor
      const [cx, cz, w, d] = rect
      expect(Math.abs(x - cx), key).toBeLessThanOrEqual(w / 2)
      expect(Math.abs(z - cz), key).toBeLessThanOrEqual(d / 2)
    }
  })
})
