/// <reference types="node" />
import { existsSync } from 'node:fs'
import path from 'node:path'
import { describe, expect, it } from 'vitest'
import { scannedByTailwind, sharedLibraries } from '@/test/modulePackage'
import { MODULE_BUILDS } from '../../modules.config'

it('selects only module builds that hold a manifest', () => {
  for (const { root } of MODULE_BUILDS) {
    expect(existsSync(path.join(root, 'src/manifest.tsx')), root).toBe(true)
  }
})

describe.runIf(MODULE_BUILDS.length > 0)('module packages', () => {
  const libraries = MODULE_BUILDS.flatMap(({ key, root }) =>
    sharedLibraries(root).map((library) => ({ key, ...library })),
  )

  it.each(libraries)('$key resolves $name to the app instance', ({ dir, appDir }) => {
    expect(dir).toBe(appDir)
  })

  it.each(MODULE_BUILDS.map(({ key, root }) => [key, root]))(
    'tailwind scans the %s module package',
    (_key, root) => {
      expect(scannedByTailwind(root)).toBe(true)
    },
  )
})

describe('module kit package', () => {
  const kitRoot = path.resolve(import.meta.dirname, '../../../packages/module-kit')

  it('exists as a workspace package', () => {
    expect(existsSync(path.join(kitRoot, 'package.json'))).toBe(true)
  })

  it.each(sharedLibraries(kitRoot))('resolves $name to the app instance', ({ dir, appDir }) => {
    expect(dir).toBe(appDir)
  })

  it('is scanned by tailwind', () => {
    expect(scannedByTailwind(kitRoot)).toBe(true)
  })
})
