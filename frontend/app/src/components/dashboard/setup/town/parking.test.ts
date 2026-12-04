import { describe, expect, it } from 'vitest'
import { vehiclePose, type PathPoint } from '@green-ecolution/module-kit/components/town/path'
import { WHEELBASE } from '@green-ecolution/module-kit/components/town/VehicleBase'
import { DEPOT_SECONDS, type TourFrame } from './choreography'
import { baysOf, truckPose } from './parking'
import { parkingBays, tourPath } from './townPlan'

const bayA = parkingBays[0]
const bayB = parkingBays[1]
const leaving = vehiclePose(tourPath, 0, WHEELBASE)
const arriving = vehiclePose(tourPath, 1, WHEELBASE)
const frame = (module: string | null, along = 0): TourFrame => ({
  module,
  along,
  site: null,
  work: 0,
})

const expectPose = (pose: PathPoint, expected: PathPoint) => {
  expect(pose.at[0]).toBeCloseTo(expected.at[0])
  expect(pose.at[1]).toBeCloseTo(expected.at[1])
  expect(Math.cos(pose.heading - expected.heading)).toBeCloseTo(1)
}

describe('truckPose', () => {
  it('keeps a vehicle in its bay while it is not its turn', () => {
    expectPose(truckPose('a', bayA, { frame: frame(null), previous: null, sinceTurn: 5 }), bayA)
    expectPose(truckPose('a', bayA, { frame: frame('b', 0.4), previous: 'a', sinceTurn: 9 }), bayA)
  })

  it('follows the tour while the vehicle drives', () => {
    const pose = truckPose('a', bayA, { frame: frame('a', 0.3), previous: null, sinceTurn: 9 })
    expectPose(pose, vehiclePose(tourPath, 0.3, WHEELBASE))
  })

  it('pulls out of its bay to the gate in the second half of the depot pause', () => {
    const turn = (sinceTurn: number) => ({ frame: frame('b'), previous: 'a', sinceTurn })
    expectPose(truckPose('b', bayB, turn(0)), bayB)
    expectPose(truckPose('b', bayB, turn(DEPOT_SECONDS / 2)), bayB)
    expectPose(truckPose('b', bayB, turn(DEPOT_SECONDS)), leaving)
  })

  it('clears the gate for its bay in the first half of the depot pause', () => {
    const turn = (sinceTurn: number) => ({ frame: frame('b'), previous: 'a', sinceTurn })
    expectPose(truckPose('a', bayA, turn(0)), arriving)
    expectPose(truckPose('a', bayA, turn(DEPOT_SECONDS / 2)), bayA)
  })

  it('takes a single vehicle back to its bay and out again', () => {
    const turn = (sinceTurn: number) => ({ frame: frame('a'), previous: 'a', sinceTurn })
    expectPose(truckPose('a', bayA, turn(0)), arriving)
    expectPose(truckPose('a', bayA, turn(DEPOT_SECONDS / 2)), bayA)
    expectPose(truckPose('a', bayA, turn(DEPOT_SECONDS)), leaving)
  })

  it('never puts the leaving and the returning vehicle at the gate at once', () => {
    for (let sinceTurn = 0; sinceTurn <= DEPOT_SECONDS; sinceTurn += 0.05) {
      const turn = { frame: frame('b'), previous: 'a', sinceTurn }
      const a = truckPose('a', bayA, turn).at
      const b = truckPose('b', bayB, turn).at
      expect(Math.hypot(a[0] - b[0], a[1] - b[1])).toBeGreaterThan(4)
    }
  })

  it('goes between bay and gate along the road, clear of every other bay', () => {
    // A bay holds a vehicle 3.4 wide from the kerb to its rear, on its side of the road.
    const inBay = ([x, z]: readonly [number, number], bay: PathPoint) =>
      Math.sign(x) === Math.sign(bay.at[0]) &&
      Math.abs(x) > 3.4 - 1.7 &&
      Math.abs(z - bay.at[1]) < 3.4
    parkingBays.forEach((bay, index) => {
      const others = parkingBays.filter((_, other) => other !== index)
      for (let sinceTurn = 0; sinceTurn <= DEPOT_SECONDS; sinceTurn += 0.05) {
        const out = truckPose('a', bay, { frame: frame('a'), previous: 'b', sinceTurn }).at
        const back = truckPose('a', bay, { frame: frame('b'), previous: 'a', sinceTurn }).at
        for (const other of others) {
          expect(inBay(out, other)).toBe(false)
          expect(inBay(back, other)).toBe(false)
        }
      }
    })
  })
})

describe('baysOf', () => {
  const truck = { Truck: () => null }
  const module = (key: string, parts: { Truck?: () => null }) => ({ key, parts })

  it('gives the bays to the modules with a vehicle, in order, and none to the others', () => {
    const bays = baysOf([module('a', {}), module('b', truck), module('c', {}), module('d', truck)])

    expect(bays).toEqual({ b: parkingBays[0], d: parkingBays[1] })
  })

  it('keeps handing out bays past the last one', () => {
    const keys = Array.from({ length: parkingBays.length + 1 }, (_, index) => `m${index}`)
    const bays = baysOf(keys.map((key) => module(key, truck)))

    expect(Object.keys(bays)).toEqual(keys)
    expect(bays[keys[parkingBays.length]]).toBe(parkingBays[0])
  })
})
