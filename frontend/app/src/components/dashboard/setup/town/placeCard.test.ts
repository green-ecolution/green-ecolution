import { describe, expect, it } from 'vitest'
import { CARD_WIDTH, placeCard } from './placeCard'

describe('placeCard', () => {
  // A 375 px phone: the stage is about 303 × 227 px.
  const phone = { width: 303, height: 227 }

  it('puts the card below a marker in the upper half', () => {
    expect(placeCard([90, 95], phone)).toEqual({ left: 12, top: 109 })
  })

  it('hangs the card from its bottom above a marker in the lower half', () => {
    expect(placeCard([200, 133], phone)).toEqual({ left: 31, bottom: 146 })
  })

  it('prefers the room above, where the card hides nothing of the place', () => {
    const wide = { width: 760, height: 560 }
    expect(placeCard([380, 250], wide)).toEqual({ left: 250, bottom: 362 })
  })

  it('picks the side with more room where the card does not fit above', () => {
    for (const y of [20, 95, 115, 128, 133, 200]) {
      const placement = placeCard([150, y], phone)
      const roomAbove = y - 52
      const roomBelow = phone.height - y - 14
      expect('top' in placement, `y=${y}`).toBe(roomBelow > roomAbove)
    }
  })

  it('keeps the card inside the stage horizontally', () => {
    const wide = { width: 760, height: 560 }
    expect(placeCard([0, 300], wide).left).toBe(12)
    expect(placeCard([760, 300], wide).left).toBe(760 - CARD_WIDTH - 12)
    expect(placeCard([380, 300], wide).left).toBe(380 - CARD_WIDTH / 2)
  })

  it('measures the room above against the height of a taller card', () => {
    const wide = { width: 663, height: 497 }
    expect(placeCard([300, 240], wide, 300)).toHaveProperty('bottom')
    expect(placeCard([300, 240], wide, 300, 220)).toEqual({ left: 150, top: 254 })
  })
})
