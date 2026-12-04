import { Vector3 } from 'three'
import { describe, expect, it } from 'vitest'
import type { TownSite } from '@green-ecolution/module-kit/components/town/types'
import { PIT_TOP, treePit } from './trees'
import {
  BARREL_PITCH,
  jetArcFor,
  jetGeometry,
  jetPoint,
  jetRadius,
  jetSpan,
  monitorYaw,
  shapeJet,
  wateringOf,
  type JetArc,
} from './waterJet'

const arc: JetArc = { from: new Vector3(2, 4, 1), to: new Vector3(-3, 0.3, 5), rise: 0.7 }

describe('jetSpan', () => {
  it('is empty before and after the watering', () => {
    expect(jetSpan(0)).toEqual({ tail: 0, head: 0 })
    expect(jetSpan(1)).toEqual({ tail: 1, head: 1 })
  })

  it('reaches from the nozzle to the ground in the middle', () => {
    expect(jetSpan(0.5)).toEqual({ tail: 0, head: 1 })
  })

  it('shoots out first and breaks off at the nozzle at the end', () => {
    let previous = jetSpan(0)
    for (let step = 1; step <= 100; step++) {
      const next = jetSpan(step / 100)
      expect(next.head).toBeGreaterThanOrEqual(previous.head)
      expect(next.tail).toBeGreaterThanOrEqual(previous.tail)
      expect(next.tail).toBeLessThanOrEqual(next.head)
      previous = next
    }
    expect(jetSpan(0.05).head).toBeGreaterThan(0)
    expect(jetSpan(0.05).head).toBeLessThan(1)
    expect(jetSpan(0.95).tail).toBeGreaterThan(0)
    expect(jetSpan(0.95).tail).toBeLessThan(1)
  })
})

describe('jetPoint', () => {
  const at = (share: number) => jetPoint(arc, share, new Vector3())

  it('starts at the nozzle and lands on the target', () => {
    expect(at(0).distanceTo(arc.from)).toBeCloseTo(0)
    expect(at(1).distanceTo(arc.to)).toBeCloseTo(0)
  })

  it('climbs by the rise above the nozzle and only falls after that', () => {
    let highest = -Infinity
    let highestAt = 0
    for (let step = 0; step <= 200; step++) {
      const y = at(step / 200).y
      if (y > highest) {
        highest = y
        highestAt = step / 200
      }
    }
    expect(highest - arc.from.y).toBeCloseTo(arc.rise, 2)
    expect(highestAt).toBeGreaterThan(0)
    expect(highestAt).toBeLessThan(0.5)
    for (let step = Math.ceil(highestAt * 200) + 1; step <= 200; step++) {
      expect(at(step / 200).y).toBeLessThan(at((step - 1) / 200).y)
    }
  })

  it('moves on evenly over the ground', () => {
    const half = at(0.5)
    expect(half.x).toBeCloseTo((arc.from.x + arc.to.x) / 2)
    expect(half.z).toBeCloseTo((arc.from.z + arc.to.z) / 2)
  })
})

describe('shapeJet', () => {
  const bounds = (tail: number, head: number) => {
    const geometry = jetGeometry()
    shapeJet(geometry, arc, tail, head, 0)
    geometry.computeBoundingBox()
    return geometry.boundingBox!
  }

  it('fills only the stretch the water is on', () => {
    const full = bounds(0, 1)
    const started = bounds(0, 0.3)
    const ending = bounds(0.7, 1)

    expect(full.max.x).toBeGreaterThan(arc.from.x - 0.5)
    expect(full.min.x).toBeLessThan(arc.to.x + 0.5)
    expect(started.min.x).toBeGreaterThan(jetPoint(arc, 0.3, new Vector3()).x - 0.5)
    expect(ending.max.x).toBeLessThan(jetPoint(arc, 0.7, new Vector3()).x + 0.5)
  })

  it('closes a loose end to a tip', () => {
    const geometry = jetGeometry()
    shapeJet(geometry, arc, 0, 0.5, 0)
    const position = geometry.getAttribute('position')
    const tip = jetPoint(arc, 0.5, new Vector3())
    const lastVertex = new Vector3().fromBufferAttribute(position, position.count - 3)
    expect(lastVertex.distanceTo(tip)).toBeCloseTo(0)
  })
})

describe('jetRadius', () => {
  it('widens towards where it lands', () => {
    for (let step = 1; step <= 20; step++) {
      expect(jetRadius(step / 20)).toBeGreaterThan(jetRadius((step - 1) / 20))
    }
    expect(jetRadius(1)).toBeGreaterThan(jetRadius(0) * 2)
  })
})

describe('wateringOf', () => {
  it('holds the water back while the monitor turns, then runs it over the rest of the stop', () => {
    expect(wateringOf(0)).toBe(0)
    expect(wateringOf(0.1)).toBe(0)
    expect(wateringOf(1)).toBe(1)
    let previous = 0
    for (let step = 1; step <= 100; step++) {
      const next = wateringOf(step / 100)
      expect(next).toBeGreaterThanOrEqual(previous)
      previous = next
    }
  })
})

// A site beside a road running along +x, the vehicle facing down the road.
const roadside: TownSite = {
  at: [10, 5],
  gutter: [10, 2.1],
  stop: { at: [10, 0], heading: Math.PI / 2 },
}
// The same, with the vehicle driving the other way.
const backwards: TownSite = { ...roadside, stop: { at: [10, 0], heading: -Math.PI / 2 } }

describe('jetArcFor', () => {
  it.each([roadside, backwards])('lands in the pit of the site', (site) => {
    const { to } = jetArcFor(site)
    expect(to.y).toBeCloseTo(PIT_TOP)
    expect(Math.hypot(to.x - site.at[0], to.z - site.at[1])).toBeLessThan(
      treePit.radius - treePit.kerbWidth,
    )
  })

  it.each([roadside, backwards])('leaves from above the vehicle on its stop', (site) => {
    const { from } = jetArcFor(site)
    expect(from.y).toBeGreaterThan(4)
    expect(Math.hypot(from.x - site.stop.at[0], from.z - site.stop.at[1])).toBeLessThan(2)
  })

  it('leaves along the barrel', () => {
    const jet = jetArcFor(roadside)
    const near = jetPoint(jet, 0.001, new Vector3())
    const climb = near.y - jet.from.y
    const ground = Math.hypot(near.x - jet.from.x, near.z - jet.from.z)
    expect(Math.atan2(climb, ground)).toBeCloseTo(BARREL_PITCH, 2)
  })
})

describe('monitorYaw', () => {
  it.each([roadside, backwards])('turns the barrel on the vehicle towards the landing', (site) => {
    const { from, to } = jetArcFor(site)
    const bearing = Math.atan2(to.x - from.x, to.z - from.z)
    const onRoad = monitorYaw(site) + site.stop.heading
    expect(Math.cos(onRoad - bearing)).toBeCloseTo(1, 5)
  })
})
