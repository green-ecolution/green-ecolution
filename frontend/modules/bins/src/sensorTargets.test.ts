import { describe, expect, it } from 'vitest'
import { binRoots } from './api/roots'
import { binsManifest } from './manifest'
import { binSensorTarget } from './sensorTargets'

describe('binSensorTarget', () => {
  it('is the bins module’s only sensor target and refreshes the bins', () => {
    expect(binsManifest.targets).toEqual([binSensorTarget])
    expect(binSensorTarget.kind).toBe('bin')
    expect(binSensorTarget.labelKey).toBe('bins:sensor.target.bin')
    expect(binSensorTarget.invalidate).toEqual(binRoots.bin)
    expect(binSensorTarget.listFilter).toBeUndefined()
  })
})
