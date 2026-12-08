import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  statSync,
  writeFileSync,
} from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { VALIDATION_KEYS } from '@green-ecolution/domain-wasm'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import { discoverModules, MODULE_BUILDS } from '../../modules.config'
import type { ModuleBuild } from './buildConfig'
import { moduleManifests } from '@green-ecolution/module-kit/modules/registry'
import type { ModuleManifest } from '@green-ecolution/module-kit/modules/types'

const SRC = path.resolve(import.meta.dirname, '..')
const LOCALES = path.join(SRC, 'locales')
const APP_ROOT = path.resolve(SRC, '..')
const MODULE_PACKAGES = path.resolve(SRC, '../../modules')
const KIT_SRC = path.resolve(SRC, '../../packages/module-kit/src')
const KIT_PACKAGE = '@green-ecolution/module-kit'
const REGISTRY = path.join(KIT_SRC, 'modules/registry')
// Every module package on disk, whatever GE_MODULES selects for the build.
const ALL_MODULES = discoverModules(MODULE_PACKAGES)
// The registry reaches the modules only through `virtual:module-manifests`.
const COMPOSITION_ROOTS = new Set(['routeTree.gen.ts', 'routeTree.selection.gen.ts'])
const ACTIONS = 'read|create|update|delete'

/**
 * URL prefixes of the routes a module adds. Its routes directory mirrors the
 * app's, so a path belongs to the module from the first entry the app's
 * directory does not have.
 */
function ownedRoutePrefixes(appRoutes: string, moduleRoutes: string): string[] {
  const owned = new Set<string>()
  const walk = (relative: string) => {
    for (const entry of readdirSync(path.join(moduleRoutes, relative), { withFileTypes: true })) {
      const next = path.join(relative, entry.name)
      if (entry.isDirectory() && existsSync(path.join(appRoutes, next))) {
        walk(next)
        continue
      }
      if (!entry.isDirectory() && !/\.[jt]sx?$/.test(entry.name)) continue
      if (/\.(test|spec)\.[jt]sx?$/.test(entry.name)) continue
      const name = entry.isDirectory() ? entry.name : entry.name.replace(/\.[jt]sx?$/, '')
      if (!entry.isDirectory() && (name === 'index' || name === 'route')) continue
      const segments = [...relative.split(path.sep), name].filter((s) => s && !s.startsWith('_'))
      if (segments.length > 0) owned.add(`/${segments.join('/')}`)
    }
  }
  walk('')
  return [...owned].sort()
}

function apiIdentifiers(moduleRoot: string): string[] {
  return ['src/api/client.ts', 'src/api/queries.ts']
    .map((file) => path.join(moduleRoot, file))
    .filter((file) => existsSync(file))
    .flatMap((file) =>
      [...readFileSync(file, 'utf8').matchAll(/^export (?:const|function) (\w+)/gm)].map(
        ([, name]) => name,
      ),
    )
    .sort()
}

const escaped = (term: string) => term.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')

/** The npm names of the module packages, read from their `package.json`. */
function packageNames(builds: readonly ModuleBuild[]): string[] {
  return builds.flatMap(({ root }) => {
    const manifest = path.join(root, 'package.json')
    if (!existsSync(manifest)) return []
    const { name } = JSON.parse(readFileSync(manifest, 'utf8')) as { name?: string }
    return name ? [name] : []
  })
}

const namesPackage = (names: readonly string[], specifier: string) =>
  names.some((name) => specifier === name || specifier.startsWith(`${name}/`))

/** Every rule follows from the module packages and their manifests. */
function forbidden(
  builds: readonly ModuleBuild[],
  manifests: readonly ModuleManifest[],
  appRoutes: string,
): [string, RegExp][] {
  const rules: [string, RegExp][] = []
  // An empty alternation would match every file.
  const derive = (label: string, terms: readonly string[], pattern: (any: string) => RegExp) => {
    if (terms.length > 0) rules.push([label, pattern(terms.map(escaped).join('|'))])
  }
  derive(
    'imports a module package',
    packageNames(builds),
    (any) => new RegExp(`['"\`](${any})(?=['"\`/])`),
  )
  const keys = builds.map(({ key }) => key)
  derive('names a module package path', keys, (any) => new RegExp(`modules/(${any})\\b`))
  derive(
    'links a module route',
    builds.flatMap(({ root, routesDirectory }) =>
      routesDirectory ? ownedRoutePrefixes(appRoutes, path.join(root, routesDirectory)) : [],
    ),
    (any) => new RegExp(`['"\`](${any})\\b`),
  )
  derive(
    'uses a module api',
    builds.flatMap(({ root }) => apiIdentifiers(root)),
    (any) => new RegExp(`\\b(${any})\\b`),
  )
  // As a literal or an unquoted object key: `'things'`, `{ things: false }`.
  derive(
    'names a module',
    keys,
    (any) => new RegExp(`['"](${any})['"]|(?<![\\w$.])(${any})\\s*:(?!:)`),
  )
  derive(
    'names a module resource',
    manifests.flatMap(({ resources }) => (resources ?? []).map(({ key }) => key)),
    (any) => new RegExp(`\\b(${any}):(${ACTIONS})\\b`),
  )
  // As a literal, a key segment or a property: `'water'`, `kind.water`, `capacities.water`.
  derive(
    'names a capacity kind of a module',
    capacityKinds(manifests),
    (any) => new RegExp(`['"\`.](${any})\\b`),
  )
  // Only as a literal or an `ability.` key: `plan.distance` is the core's own route length.
  derive(
    'names a sensor ability of a module',
    moduleAbilities(manifests),
    (any) => new RegExp(`(['"\`]|ability\\.)(${any})\\b`),
  )
  return rules
}

const capacityKinds = (manifests: readonly ModuleManifest[]) =>
  manifests.flatMap(({ capacities }) => (capacities ?? []).map(({ kind }) => kind))

const moduleAbilities = (manifests: readonly ModuleManifest[]) =>
  manifests.flatMap(({ abilities }) => (abilities ?? []).map(({ ability }) => ability))

function sourceFiles(dir: string): string[] {
  return readdirSync(dir).flatMap((entry) => {
    const full = path.join(dir, entry)
    if (statSync(full).isDirectory()) return sourceFiles(full)
    return /\.(ts|tsx)$/.test(entry) ? [full] : []
  })
}

const isTestFile = (file: string) => /\.(test|spec)\.tsx?$/.test(file)

const inside = (target: string, dir: string) => target === dir || target.startsWith(dir + path.sep)

/** Where a specifier may land; a root-absolute one is either app-root relative or a file path. */
function resolveSpecifier(file: string, specifier: string): string[] {
  const fixedPart = specifier.replace(/[*?{[].*$/, '')
  if (fixedPart.startsWith('@/')) return [path.join(SRC, fixedPart.slice(2))]
  if (fixedPart.startsWith(`${KIT_PACKAGE}/`))
    return [path.join(KIT_SRC, fixedPart.slice(KIT_PACKAGE.length + 1))]
  if (fixedPart.startsWith('.')) return [path.resolve(path.dirname(file), fixedPart)]
  if (fixedPart.startsWith('/')) return [path.join(APP_ROOT, fixedPart), path.resolve(fixedPart)]
  return []
}

const STRING = /['"`]([^'"`]+)['"`]/g

// A test names fixture paths in plain strings, so only what it loads counts:
// imports, mocks and every entry of a glob.
const LOADING_CALL =
  /(?:\bfrom\s+|\bimport\s+|\bimport\s*\(\s*|vi\.(?:mock|doMock|importActual|importMock)(?:<[^>]*>)?\(\s*)['"`]([^'"`]+)['"`]/g
const GLOB_CALL = /import\.meta\.glob(?:<[^>]*>)?\(\s*(\[[^\]]*\]|['"`][^'"`]*['"`])/g

function loadedSpecifiers(source: string): string[] {
  return [
    ...[...source.matchAll(LOADING_CALL)].map(([, specifier]) => specifier),
    ...[...source.matchAll(GLOB_CALL)].flatMap(([, patterns]) =>
      [...patterns.matchAll(STRING)]
        .map(([, pattern]) => pattern)
        .filter((pattern) => !pattern.startsWith('!')),
    ),
  ]
}

function loadsModulePackage(
  file: string,
  source: string,
  modulePackages: string,
  names: readonly string[],
): boolean {
  return loadedSpecifiers(source).some(
    (specifier) =>
      namesPackage(names, specifier) ||
      resolveSpecifier(file, specifier).some((target) => inside(target, modulePackages)),
  )
}

const MOCK_WITH_FACTORY =
  /vi\.(?:mock|doMock)\(\s*(?:import\s*\(\s*)?['"`]([^'"`]+)['"`]\s*\)?\s*,\s*(?:async\s*)?(?:function\s*[\w$]*\s*)?(?:\(([^)]*)\)|([A-Za-z_$][\w$]*)\s*=>)/g
const IMPORT_ACTUAL = /vi\.importActual(?:<[^>]*>)?\(\s*['"`]([^'"`]+)['"`]/g

const isRegistry = (file: string, specifier: string) =>
  resolveSpecifier(file, specifier).some(
    (target) => target.replace(/\.(ts|tsx|js)$/, '') === REGISTRY,
  )

/**
 * Spreading the actual registry into a mock hands the test every real module
 * again: through `importActual`, or a mock factory that takes `importOriginal`.
 */
function spreadsRealRegistry(file: string, source: string): boolean {
  const viaFactory = [...source.matchAll(MOCK_WITH_FACTORY)].some(
    ([, specifier, params = '', bare]) =>
      (params.trim() !== '' || bare !== undefined) && isRegistry(file, specifier),
  )
  const viaActual = [...source.matchAll(IMPORT_ACTUAL)].some(([, specifier]) =>
    isRegistry(file, specifier),
  )
  return viaFactory || viaActual
}

const ROUTE_TREE = path.join(SRC, 'routeTree.gen')
const ROUTE_TREE_SPECIFIER = '@/routeTree.gen'

/** A build for a module selection swaps the route tree only behind its alias. */
function loadsRouteTreeBypassingAlias(file: string, source: string): boolean {
  return loadedSpecifiers(source).some(
    (specifier) =>
      specifier !== ROUTE_TREE_SPECIFIER &&
      resolveSpecifier(file, specifier).some(
        (target) => target.replace(/\.(ts|tsx|js)$/, '') === ROUTE_TREE,
      ),
  )
}

// Every relative path literal counts, not only import specifiers: a glob or a
// `new URL(…)` reaches a module package just as well.
const RELATIVE_PATH = /['"`](\.{1,2}\/[^'"`]*)['"`]/g

function reachesModulePackage(file: string, source: string, modulePackages: string): boolean {
  return [...source.matchAll(RELATIVE_PATH)].some(([, specifier]) =>
    resolveSpecifier(file, specifier).some((target) => inside(target, modulePackages)),
  )
}

interface Crossing {
  dirs: readonly string[]
  packages: readonly string[]
}

/** Whether a file loads something inside `dirs` or one of `packages`; tests count only what they load. */
function crosses(file: string, source: string, into: Crossing): boolean {
  const literals = isTestFile(file)
    ? []
    : [...source.matchAll(RELATIVE_PATH)].map(([, specifier]) => specifier)
  return [...loadedSpecifiers(source), ...literals].some(
    (specifier) =>
      namesPackage(into.packages, specifier) ||
      resolveSpecifier(file, specifier).some((target) =>
        into.dirs.some((dir) => inside(target, dir)),
      ),
  )
}

type ModuleKind = ModuleManifest['kind']

interface ModuleIdentity {
  key: string
  kind: ModuleKind
}

const modulePackageName = (key: string) => `@green-ecolution/module-${key}`

/**
 * Inventories load no module package; a task loads only the `/public` surface
 * of the inventory it builds on. A specifier naming no module package is not
 * this rule's business.
 */
function allowedModuleImport(
  from: ModuleIdentity,
  specifier: string,
  manifests: readonly ModuleIdentity[],
): boolean {
  const named = manifests.find(({ key }) => namesPackage([modulePackageName(key)], specifier))
  if (!named || named.key === from.key) return true
  return (
    from.kind.type === 'task' &&
    from.kind.buildsOn === named.key &&
    named.kind.type === 'inventory' &&
    specifier === `${modulePackageName(named.key)}/public`
  )
}

interface Catalog {
  [key: string]: string | Catalog
}

function leafKeys(node: Catalog | string | undefined, prefix = ''): string[] {
  if (node === undefined) return []
  if (typeof node === 'string') return [prefix]
  return Object.entries(node).flatMap(([key, child]) =>
    leafKeys(child, prefix ? `${prefix}.${key}` : key),
  )
}

function textAt(catalog: Catalog, key: string): Catalog | string | undefined {
  return key
    .split('.')
    .reduce<Catalog | string | undefined>(
      (node, part) => (typeof node === 'object' ? node[part] : undefined),
      catalog,
    )
}

/**
 * The sections of the validation texts that belong to the modules: for every
 * module key the shortest prefix no core key starts with. A core key a module
 * words for itself yields none, so that stays allowed.
 */
function moduleOwnedSections(moduleKeys: readonly string[], coreKeys: readonly string[]): string[] {
  const inCore = (prefix: string) =>
    coreKeys.some((key) => key === prefix || key.startsWith(`${prefix}.`))
  const owned = moduleKeys.flatMap((key) => {
    const parts = key.split('.')
    const prefixes = parts.map((_, index) => parts.slice(0, index + 1).join('.'))
    return prefixes.filter((prefix) => !inCore(prefix)).slice(0, 1)
  })
  return [...new Set(owned)].sort()
}

function moduleCatalogs(moduleRoot: string, language: string): Catalog[] {
  const dir = path.join(moduleRoot, 'src/locales', language)
  if (!existsSync(dir)) return []
  return readdirSync(dir)
    .filter((entry) => entry.endsWith('.json'))
    .map((entry) => JSON.parse(readFileSync(path.join(dir, entry), 'utf8')) as Catalog)
}

const coreCatalog = (language: string, namespace: string) =>
  JSON.parse(readFileSync(path.join(LOCALES, language, `${namespace}.json`), 'utf8')) as Catalog

describe('core boundary', () => {
  // The boundary test itself spells module terms and paths out as fixtures.
  const files = sourceFiles(SRC).filter(
    (f) => !COMPOSITION_ROOTS.has(path.relative(SRC, f)) && f !== import.meta.filename,
  )
  const tests = files.filter(isTestFile)
  // Test support (fixtures, MSW handlers) is checked like production code.
  const sources = files.filter((f) => !isTestFile(f))

  it.each(forbidden(MODULE_BUILDS, moduleManifests, path.join(SRC, 'routes')))(
    'no core file %s',
    (_label, pattern) => {
      const offenders = files.filter((f) => pattern.test(readFileSync(f, 'utf8')))
      expect(offenders.map((f) => path.relative(SRC, f))).toEqual([])
    },
  )

  it('no core file reaches a module package by relative path', () => {
    const offenders = sources.filter((f) =>
      reachesModulePackage(f, readFileSync(f, 'utf8'), MODULE_PACKAGES),
    )
    expect(offenders.map((f) => path.relative(SRC, f))).toEqual([])
  })

  it('no core test loads a module package, not even by glob', () => {
    const offenders = tests.filter((f) =>
      loadsModulePackage(f, readFileSync(f, 'utf8'), MODULE_PACKAGES, packageNames(MODULE_BUILDS)),
    )
    expect(offenders.map((f) => path.relative(SRC, f))).toEqual([])
  })

  it('no core file spreads the real registry into a mock', () => {
    const offenders = files.filter((f) => spreadsRealRegistry(f, readFileSync(f, 'utf8')))
    expect(offenders.map((f) => path.relative(SRC, f))).toEqual([])
  })

  it('every core file loads the route tree through its alias', () => {
    const offenders = files.filter((f) => loadsRouteTreeBypassingAlias(f, readFileSync(f, 'utf8')))
    expect(offenders.map((f) => path.relative(SRC, f))).toEqual([])
  })

  const languages = readdirSync(LOCALES)

  it.each(languages)('the %s validation catalog holds no section of a module', (language) => {
    const moduleKeys = MODULE_BUILDS.flatMap(({ root }) =>
      moduleCatalogs(root, language).flatMap(({ validation }) => leafKeys(validation)),
    )
    const core = coreCatalog(language, 'validation')
    const offenders = moduleOwnedSections(moduleKeys, VALIDATION_KEYS).filter(
      (section) => textAt(core, section) !== undefined,
    )
    expect(offenders.map((section) => `validation.json: ${section}`)).toEqual([])
  })

  it.each(languages)('no %s core catalog names a capacity kind of a module', (language) => {
    const kinds = new Set(capacityKinds(moduleManifests))
    const offenders = readdirSync(path.join(LOCALES, language))
      .filter((file) => file.endsWith('.json'))
      .flatMap((file) =>
        leafKeys(coreCatalog(language, file.replace(/\.json$/, '')))
          .filter((key) => key.split('.').some((segment) => kinds.has(segment)))
          .map((key) => `${file}: ${key}`),
      )
    expect(offenders).toEqual([])
  })

  it.each(languages)('the %s sensor catalog labels no ability of a module', (language) => {
    const core = coreCatalog(language, 'sensor')
    const offenders = moduleAbilities(moduleManifests).filter(
      (ability) => textAt(core, `ability.${ability}`) !== undefined,
    )
    expect(offenders.map((ability) => `sensor.json: ability.${ability}`)).toEqual([])
  })

  it.each(languages)('the %s settings catalog names no role template of a module', (language) => {
    const core = coreCatalog(language, 'settings')
    const offenders = moduleManifests
      .flatMap(({ roleTemplates }) => (roleTemplates ?? []).map(({ key }) => key))
      .filter((key) => textAt(core, `roles.templateName.${key}`) !== undefined)
    expect(offenders.map((key) => `settings.json: roles.templateName.${key}`)).toEqual([])
  })
})

describe('module-kit boundary', () => {
  const files = sourceFiles(KIT_SRC)

  it('no kit file loads the app or a module package', () => {
    const into = { dirs: [APP_ROOT, MODULE_PACKAGES], packages: packageNames(ALL_MODULES) }
    const offenders = files.filter((f) => crosses(f, readFileSync(f, 'utf8'), into))
    expect(offenders.map((f) => path.relative(KIT_SRC, f))).toEqual([])
  })

  it.each(forbidden(ALL_MODULES, moduleManifests, path.join(SRC, 'routes')))(
    'no kit file %s',
    (_label, pattern) => {
      const offenders = files.filter((f) => pattern.test(readFileSync(f, 'utf8')))
      expect(offenders.map((f) => path.relative(KIT_SRC, f))).toEqual([])
    },
  )

  it('no kit file spreads the real registry into a mock', () => {
    const offenders = files.filter((f) => spreadsRealRegistry(f, readFileSync(f, 'utf8')))
    expect(offenders.map((f) => path.relative(KIT_SRC, f))).toEqual([])
  })
})

describe.runIf(ALL_MODULES.length > 0)('module package boundary', () => {
  const filesOf = (root: string) => sourceFiles(path.join(root, 'src'))

  // allowedModuleImport derives a module's package name from its key
  it.each(ALL_MODULES)('$key is published under the name its key implies', (build) => {
    expect(packageNames([build])).toEqual([modulePackageName(build.key)])
  })

  it.each(ALL_MODULES)('$key loads no app file', ({ root }) => {
    const into = { dirs: [APP_ROOT], packages: [] }
    const offenders = filesOf(root).filter((f) => crosses(f, readFileSync(f, 'utf8'), into))
    expect(offenders.map((f) => path.relative(root, f))).toEqual([])
  })

  it.each(ALL_MODULES)('$key loads no other module package', ({ key, root }) => {
    const others = ALL_MODULES.filter((build) => build.key !== key)
    const from = moduleManifests.find((manifest) => manifest.key === key)
    // Without the module in the build (GE_MODULES) its kind is unknown, so only
    // the directory check runs; the runs with every module judge its imports.
    const allowed = (specifier: string) =>
      !from || allowedModuleImport(from, specifier, moduleManifests)
    const into = { dirs: others.map((build) => build.root), packages: [] }
    const offenders = filesOf(root).filter((f) => {
      const source = readFileSync(f, 'utf8')
      return crosses(f, source, into) || !loadedSpecifiers(source).every(allowed)
    })
    expect(offenders.map((f) => path.relative(root, f))).toEqual([])
  })
})

describe('derived terms', () => {
  let dir: string

  beforeEach(() => {
    dir = mkdtempSync(path.join(os.tmpdir(), 'boundary-'))
  })
  afterEach(() => {
    rmSync(dir, { recursive: true, force: true })
  })

  const file = (relative: string, content = '') => {
    const full = path.join(dir, relative)
    mkdirSync(path.dirname(full), { recursive: true })
    writeFileSync(full, content)
  }

  it('names the first segment a module adds below a shared path', () => {
    file('app/_protected/map/index.tsx')
    file('module/_protected/map/thing/index.tsx')
    file('module/_protected/things/route.tsx')
    file('module/_protected/things/$thingId/index.tsx')
    file('module/_protected/things/_formular/new.tsx')

    expect(ownedRoutePrefixes(path.join(dir, 'app'), path.join(dir, 'module'))).toEqual([
      '/map/thing',
      '/things',
    ])
  })

  it('reads a route file directly below a shared path', () => {
    file('app/_protected/map/index.tsx')
    file('module/_protected/map/thing.tsx')
    file('module/_protected/map/thing.test.tsx')

    expect(ownedRoutePrefixes(path.join(dir, 'app'), path.join(dir, 'module'))).toEqual([
      '/map/thing',
    ])
  })

  it('collects the exported names of the api files and tolerates a module without them', () => {
    file('with/src/api/client.ts', 'export const thingApi = 1\nconst hidden = 2\n')
    file('with/src/api/queries.ts', 'export function thingQueries() {}\n')
    file('without/src/manifest.tsx')

    expect(apiIdentifiers(path.join(dir, 'with'))).toEqual(['thingApi', 'thingQueries'])
    expect(apiIdentifiers(path.join(dir, 'without'))).toEqual([])
  })

  it('sees every relative path that lands in a module package, not only imports', () => {
    const core = path.join(dir, 'app/src/modules/loader.ts')
    const packages = path.join(dir, 'modules')

    expect(
      reachesModulePackage(core, "import.meta.glob('../../../modules/*/src/x.ts')", packages),
    ).toBe(true)
    expect(reachesModulePackage(core, "import x from '../../../modules/a/src/x'", packages)).toBe(
      true,
    )
    expect(
      reachesModulePackage(core, "new URL('../../../modules/a/x.png', import.meta.url)", packages),
    ).toBe(true)
    expect(reachesModulePackage(core, "import y from '../lib/y'", packages)).toBe(false)
    expect(reachesModulePackage(core, "import.meta.glob('../locales/*/index.ts')", packages)).toBe(
      false,
    )
  })

  it('sees a test load a module package by import, glob, mock or alias', () => {
    const test = path.join(SRC, 'components/thing.test.tsx')
    const loads = (source: string) =>
      loadsModulePackage(test, source, MODULE_PACKAGES, ['@green-ecolution/module-a'])

    expect(loads("import x from '../../../modules/a/src/x'")).toBe(true)
    expect(loads("import.meta.glob('../../../modules/*/src/manifest.tsx')")).toBe(true)
    expect(loads("import.meta.glob(['../locales/*.json', '../../../modules/*/src/x.ts'])")).toBe(
      true,
    )
    expect(loads("import.meta.glob(['../locales/*.json', '!../../../modules/*/x.ts'])")).toBe(false)
    expect(loads("import.meta.glob('/../modules/*/src/manifest.tsx', { eager: true })")).toBe(true)
    expect(loads(`import x from '${path.join(MODULE_PACKAGES, 'a/src/x')}'`)).toBe(true)
    expect(loads("vi.mock('@/../../modules/a/src/x')")).toBe(true)
    expect(loads("vi.doMock('../../../modules/a/src/x', () => ({}))")).toBe(true)
    expect(loads("await import('@green-ecolution/module-a')")).toBe(true)
    expect(loads("vi.mock('@green-ecolution/module-a/src/x')")).toBe(true)
    expect(loads("import { x } from '@green-ecolution/module-kit/lib/router'")).toBe(false)
    expect(loads("const fixture = '../../../modules/a/src/routes'")).toBe(false)
    expect(loads("import { probe } from '@/test/probeManifest'")).toBe(false)
  })

  it('sees the route tree loaded around its alias', () => {
    const main = path.join(SRC, 'main.tsx')
    const bypasses = (source: string) => loadsRouteTreeBypassingAlias(main, source)

    expect(bypasses("import { routeTree } from './routeTree.gen'")).toBe(true)
    expect(bypasses("import { routeTree } from './routeTree.gen.ts'")).toBe(true)
    expect(bypasses("await import('/src/routeTree.gen')")).toBe(true)
    expect(bypasses("import { routeTree } from '@/routeTree.gen'")).toBe(false)
    expect(bypasses("import { router } from './lib/router'")).toBe(false)
  })

  it('sees a file cross into the app or another package', () => {
    const kitFile = path.join(KIT_SRC, 'lib/thing.ts')
    const moduleFile = path.join(MODULE_PACKAGES, 'a/src/components/thing.tsx')
    const intoApp = { dirs: [APP_ROOT], packages: [] }
    const intoB = {
      dirs: [path.join(MODULE_PACKAGES, 'b')],
      packages: ['@green-ecolution/module-b'],
    }

    expect(crosses(moduleFile, "import { x } from '@/lib/x'", intoApp)).toBe(true)
    expect(crosses(moduleFile, "vi.mock('@/api/backendApi')", intoApp)).toBe(true)
    expect(crosses(kitFile, "import x from '../../../../app/src/x'", intoApp)).toBe(true)
    expect(crosses(kitFile, "import { x } from './y'", intoApp)).toBe(false)
    expect(
      crosses(moduleFile, "import { x } from '@green-ecolution/module-kit/lib/router'", intoApp),
    ).toBe(false)
    expect(crosses(moduleFile, "import { x } from '@green-ecolution/module-b/src/x'", intoB)).toBe(
      true,
    )
    expect(crosses(moduleFile, "import x from '../../../b/src/x'", intoB)).toBe(true)
    expect(crosses(moduleFile, "import x from '../../src/x'", intoB)).toBe(false)
  })

  describe('module import rule', () => {
    const inventory: ModuleIdentity = { key: 'stock', kind: { type: 'inventory' } }
    const other: ModuleIdentity = { key: 'other', kind: { type: 'inventory' } }
    const task: ModuleIdentity = { key: 'job', kind: { type: 'task', buildsOn: 'stock' } }
    const otherTask: ModuleIdentity = { key: 'chore', kind: { type: 'task', buildsOn: 'stock' } }
    const all = [inventory, other, task, otherTask]
    const allowed = (from: ModuleIdentity, specifier: string) =>
      allowedModuleImport(from, specifier, all)

    it('an_inventory_imports_no_module', () => {
      expect(allowed(inventory, '@green-ecolution/module-other')).toBe(false)
      expect(allowed(inventory, '@green-ecolution/module-job/public')).toBe(false)
      expect(allowed(inventory, '@green-ecolution/module-kit/lib/router')).toBe(true)
    })

    it('a_task_imports_its_inventorys_public_surface', () => {
      expect(allowed(task, '@green-ecolution/module-stock/public')).toBe(true)
      expect(allowed(task, '@green-ecolution/module-kit/lib/router')).toBe(true)
    })

    it('a_task_does_not_import_its_inventorys_internals', () => {
      expect(allowed(task, '@green-ecolution/module-stock')).toBe(false)
      expect(allowed(task, '@green-ecolution/module-stock/src/api/client')).toBe(false)
      expect(allowed(task, '@green-ecolution/module-stock/public/internal')).toBe(false)
      expect(allowed(task, '@green-ecolution/module-other/public')).toBe(false)
    })

    it('a_task_does_not_import_another_task', () => {
      expect(allowed(task, '@green-ecolution/module-chore/public')).toBe(false)
      expect(allowed(task, '@green-ecolution/module-chore')).toBe(false)
      expect(allowed(otherTask, '@green-ecolution/module-stock/public')).toBe(true)
    })

    it('a task without buildsOn imports no module package', () => {
      const loose: ModuleIdentity = { key: 'loose', kind: { type: 'task' } }
      expect(
        allowedModuleImport(loose, '@green-ecolution/module-stock/public', [...all, loose]),
      ).toBe(false)
    })
  })

  it('sees a test spread the real registry into its mock, however it is spelled', () => {
    const test = path.join(SRC, 'components/thing.test.tsx')
    const spreads = (source: string, file = test) => spreadsRealRegistry(file, source)

    expect(
      spreads(
        "await vi.importActual<typeof import('@green-ecolution/module-kit/modules/registry')>('@green-ecolution/module-kit/modules/registry')",
      ),
    ).toBe(true)
    expect(
      spreads(
        "vi.importActual('../../modules/registry')",
        path.join(KIT_SRC, 'components/sensor/x.test.tsx'),
      ),
    ).toBe(true)
    expect(spreads("vi.importActual('./registry')", path.join(KIT_SRC, 'modules/x.test.ts'))).toBe(
      true,
    )
    expect(
      spreads(
        "vi.mock('@green-ecolution/module-kit/modules/registry', async (importOriginal) => ({",
      ),
    ).toBe(true)
    expect(
      spreads("vi.mock('@green-ecolution/module-kit/modules/registry', async (orig) => ({"),
    ).toBe(true)
    expect(
      spreads("vi.mock('@green-ecolution/module-kit/modules/registry', async orig => ({"),
    ).toBe(true)
    expect(
      spreads(
        "vi.mock(import('@green-ecolution/module-kit/modules/registry'), async (importOriginal) => ({",
      ),
    ).toBe(true)
    expect(
      spreads(
        "vi.doMock('@green-ecolution/module-kit/modules/registry', async (importOriginal) => ({",
      ),
    ).toBe(true)
    expect(
      spreads(
        "vi.mock('@green-ecolution/module-kit/modules/registry', async function (importOriginal) {",
      ),
    ).toBe(true)
    expect(
      spreads(
        "vi.mock('@green-ecolution/module-kit/modules/registry', () => ({ moduleManifests: [] }))",
      ),
    ).toBe(false)
    expect(
      spreads(
        "vi.mock('@green-ecolution/module-kit/modules/registry', async () => ({ moduleManifests: [] }))",
      ),
    ).toBe(false)
    expect(spreads("vi.mock('@/modules/capacities', async (importOriginal) => ({")).toBe(false)
    expect(spreads("vi.importActual('@tanstack/react-query')")).toBe(false)
  })

  it("takes a section for a module's own from the first part the core does not know", () => {
    const core = ['plan.stop_ids.empty', 'settings.map_view.out_of_range']

    expect(
      moduleOwnedSections(
        ['thing.name.empty', 'thing.name.tooLong', 'settings.thing_limit.out_of_range'],
        core,
      ),
    ).toEqual(['settings.thing_limit', 'thing'])
  })

  it('leaves a core key a module words for itself to the core', () => {
    expect(moduleOwnedSections(['plan.stop_ids.empty'], ['plan.stop_ids.empty'])).toEqual([])
  })

  it('reads the catalogs of a module per language and tolerates a module without them', () => {
    file('with/src/locales/de/things.json', '{"validation":{"thing":{"empty":"x"}}}')
    file('with/src/locales/de/index.ts')
    file('without/src/manifest.tsx')

    expect(
      moduleCatalogs(path.join(dir, 'with'), 'de').flatMap(({ validation }) =>
        leafKeys(validation),
      ),
    ).toEqual(['thing.empty'])
    expect(moduleCatalogs(path.join(dir, 'with'), 'en')).toEqual([])
    expect(moduleCatalogs(path.join(dir, 'without'), 'de')).toEqual([])
  })

  it('forbids nothing derived when there is no module', () => {
    expect(forbidden([], [], path.join(dir, 'app'))).toEqual([])
  })

  it('derives the rules of a module from its package and its manifest', () => {
    file('app/_protected/map/index.tsx')
    file('things/src/routes/_protected/things/index.tsx')
    file('things/src/api/client.ts', 'export const thingApi = 1\n')
    file('things/package.json', JSON.stringify({ name: '@green-ecolution/module-things' }))
    const manifest = {
      key: 'things',
      resources: [{ key: 'thing' }],
      abilities: [{ ability: 'fill_level' }],
    } as unknown as ModuleManifest
    const rules = new Map(
      forbidden(
        [{ key: 'things', root: path.join(dir, 'things'), routesDirectory: 'src/routes' }],
        [manifest],
        path.join(dir, 'app'),
      ),
    )

    expect(
      rules.get('imports a module package')?.test("from '@green-ecolution/module-things'"),
    ).toBe(true)
    expect(
      rules.get('imports a module package')?.test("from '@green-ecolution/module-things/x'"),
    ).toBe(true)
    expect(
      rules.get('imports a module package')?.test("from '@green-ecolution/module-kit/lib/router'"),
    ).toBe(false)
    expect(rules.get('names a module package path')?.test("from '../../modules/things/src'")).toBe(
      true,
    )
    expect(rules.get('links a module route')?.test("to: '/things'")).toBe(true)
    expect(rules.get('links a module route')?.test("to: '/sensors'")).toBe(false)
    expect(rules.get('uses a module api')?.test('thingApi.list()')).toBe(true)
    expect(rules.get('names a module')?.test("key === 'things'")).toBe(true)
    expect(rules.get('names a module')?.test("key === 'thingsx'")).toBe(false)
    expect(rules.get('names a module')?.test('modules: { things: false }')).toBe(true)
    expect(rules.get('names a module')?.test('{ alpha: true, things : false }')).toBe(true)
    expect(rules.get('names a module')?.test('{ otherthings: false }')).toBe(false)
    expect(rules.get('names a module')?.test('settings.things: x')).toBe(false)
    expect(rules.get('names a module resource')?.test("['thing:read']")).toBe(true)
    expect(
      rules.get('names a sensor ability of a module')?.test("a.ability === 'fill_level'"),
    ).toBe(true)
    expect(
      rules.get('names a sensor ability of a module')?.test('`sensor:ability.fill_level`'),
    ).toBe(true)
    expect(rules.get('names a sensor ability of a module')?.test('plan.fill_level')).toBe(false)
  })
})
