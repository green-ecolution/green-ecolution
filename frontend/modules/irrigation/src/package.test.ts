/// <reference types="node" />
import path from 'node:path'
import { describe, expect, it } from 'vitest'
import { scannedByTailwind, sharedLibraries } from '@/test/modulePackage'

const ROOT = path.resolve(import.meta.dirname, '..')

describe('the irrigation package', () => {
  it.each(sharedLibraries(ROOT))('resolves $name to the app instance', ({ dir, appDir }) => {
    expect(dir).toBe(appDir)
  })

  it('is scanned by the tailwind sources of the app', () => {
    expect(scannedByTailwind(ROOT)).toBe(true)
  })
})
