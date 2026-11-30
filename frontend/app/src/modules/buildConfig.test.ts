import { describe, expect, it } from 'vitest'
import { moduleRegistry, moduleRouteNodes, type ModuleBuild } from './buildConfig'

describe('moduleRouteNodes', () => {
  it('mounts each module routes directory relative to the app routes directory', () => {
    const nodes = moduleRouteNodes('/repo/frontend/app/src/routes', [
      {
        key: 'alpha',
        root: '/repo/frontend/modules/alpha',
        routesDirectory: 'src/routes',
      },
    ])
    expect(nodes).toEqual([
      { type: 'physical', pathPrefix: '', directory: '.' },
      { type: 'physical', pathPrefix: '', directory: '../../../modules/alpha/src/routes' },
    ])
  })

  it('keeps only the app routes when no module is registered', () => {
    expect(moduleRouteNodes('/repo/frontend/app/src/routes', [])).toEqual([
      { type: 'physical', pathPrefix: '', directory: '.' },
    ])
  })
})

describe('moduleRegistry', () => {
  const ID = 'virtual:module-manifests'

  const codeFor = (builds: readonly ModuleBuild[]) => {
    const plugin = moduleRegistry(builds)
    const resolveId = plugin.resolveId as (id: string) => string | undefined
    const load = plugin.load as (id: string) => string | undefined
    const resolved = resolveId(ID)
    expect(resolved).toBeDefined()
    return load(resolved!)
  }

  it('exports no manifest without a module', () => {
    expect(codeFor([])).toBe('export default []\n')
  })

  it('imports the manifest of every build, ordered by key', () => {
    const code = codeFor([
      { key: 'beta', root: '/repo/frontend/modules/beta' },
      { key: 'alpha', root: '/repo/frontend/modules/alpha' },
    ])
    expect(code).toBe(
      [
        'import m0 from "/repo/frontend/modules/alpha/src/manifest.tsx"',
        'import m1 from "/repo/frontend/modules/beta/src/manifest.tsx"',
        'export default [m0, m1]',
        '',
      ].join('\n'),
    )
  })

  it('leaves every other id alone', () => {
    const plugin = moduleRegistry([])
    expect(
      (plugin.resolveId as (id: string) => string | undefined)('virtual:other'),
    ).toBeUndefined()
    expect((plugin.load as (id: string) => string | undefined)('virtual:other')).toBeUndefined()
  })
})
