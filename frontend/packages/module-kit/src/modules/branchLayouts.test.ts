/// <reference types="node" />
import { existsSync, readdirSync, readFileSync } from 'node:fs'
import path from 'node:path'
import { describe, expect, it } from 'vitest'
import { moduleManifests } from './registry'

const MODULE_PACKAGES = path.resolve(import.meta.dirname, '../../../../modules')
const ROUTE_FILE = /\.[jt]sx?$/
const TEST_FILE = /\.(test|spec)\.[jt]sx?$/

const modules = readdirSync(MODULE_PACKAGES, { withFileTypes: true })
  .filter((entry) => entry.isDirectory())
  .map(({ name }) => ({ key: name, routes: path.join(MODULE_PACKAGES, name, 'src/routes') }))
  .filter(({ key }) => existsSync(path.join(MODULE_PACKAGES, key, 'src/manifest.tsx')))

const routeFiles = (dir: string): string[] =>
  readdirSync(dir, { recursive: true, encoding: 'utf8' })
    .filter((file) => ROUTE_FILE.test(file) && !TEST_FILE.test(file))
    .map((file) => file.split(path.sep).join('/'))
    .sort()

const branchesOf = (key: string) => [`_protected/${key}`, `_protected/map/${key}`]

const callsModuleRoute = (source: string, key?: string) =>
  key === undefined
    ? /\bmoduleRoute\s*\(/.test(source)
    : new RegExp(`\\bmoduleRoute\\(\\s*['"]${key}['"]`).test(source)

const withRoutes = modules.filter(({ routes }) => existsSync(routes))

describe('module branch layouts', () => {
  it('finds modules with routes', () => {
    expect(withRoutes.length).toBeGreaterThan(0)
  })

  // The branches are named by folder, the guard by manifest key; both must agree.
  it('finds the folder of every registered module under its manifest key', () => {
    const folders = new Set(modules.map(({ key }) => key))
    const strays = moduleManifests.map(({ key }) => key).filter((key) => !folders.has(key))

    expect(strays).toEqual([])
  })

  it.each(withRoutes)('$key guards each of its branches in the branch route', ({ key, routes }) => {
    const missing = branchesOf(key)
      .filter((branch) => existsSync(path.join(routes, branch)))
      .map((branch) => `${branch}/route.tsx`)
      .filter((layout) => {
        const file = path.join(routes, layout)
        return !existsSync(file) || !callsModuleRoute(readFileSync(file, 'utf8'), key)
      })

    expect(missing).toEqual([])
  })

  it.each(withRoutes)('$key calls moduleRoute nowhere below a branch route', ({ key, routes }) => {
    const layouts = new Set(branchesOf(key).map((branch) => `${branch}/route.tsx`))
    const offenders = routeFiles(routes).filter(
      (file) =>
        !layouts.has(file) && callsModuleRoute(readFileSync(path.join(routes, file), 'utf8')),
    )

    expect(offenders).toEqual([])
  })

  it.each(withRoutes)('$key keeps every route below its own key', ({ key, routes }) => {
    const outside = routeFiles(routes).filter(
      (file) => !branchesOf(key).some((branch) => file.startsWith(`${branch}/`)),
    )

    expect(outside).toEqual([])
  })
})
