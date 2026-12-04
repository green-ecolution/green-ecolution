/// <reference types="node" />
import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs'
import path from 'node:path'
import { describe, expect, it } from 'vitest'

const FRONTEND = path.resolve(import.meta.dirname, '../../..')
const KIT_ROOT = path.join(FRONTEND, 'packages/module-kit')
const KIT_NAME = '@green-ecolution/module-kit'

function sourceFiles(dir: string): string[] {
  return readdirSync(dir).flatMap((name) => {
    const file = path.join(dir, name)
    if (statSync(file).isDirectory()) return name === 'node_modules' ? [] : sourceFiles(file)
    return /\.(ts|tsx)$/.test(name) ? [file] : []
  })
}

const SPECIFIER = new RegExp(`['"\`](${KIT_NAME}/[^'"\`]+)['"\`]`, 'g')

function kitSpecifiers(dirs: readonly string[]): string[] {
  const found = dirs
    .flatMap(sourceFiles)
    .flatMap((file) => [...readFileSync(file, 'utf8').matchAll(SPECIFIER)].map(([, spec]) => spec))
  return [...new Set(found)].sort()
}

const exportsMap = (): Record<string, string> =>
  (
    JSON.parse(readFileSync(path.join(KIT_ROOT, 'package.json'), 'utf8')) as {
      exports: Record<string, string>
    }
  ).exports

describe('module-kit exports', () => {
  it('point at files that exist', () => {
    const missing = Object.entries(exportsMap()).filter(
      ([, target]) => !existsSync(path.join(KIT_ROOT, target)),
    )
    expect(missing).toEqual([])
  })

  it('cover every kit path the app, the modules and the kit itself use', () => {
    const exported = new Set(Object.keys(exportsMap()).map((key) => `${KIT_NAME}${key.slice(1)}`))
    const dirs = [
      path.join(FRONTEND, 'app'),
      ...readdirSync(path.join(FRONTEND, 'modules')).map((key) =>
        path.join(FRONTEND, 'modules', key, 'src'),
      ),
      path.join(KIT_ROOT, 'src'),
    ].filter((dir) => existsSync(dir))
    const unexported = kitSpecifiers(dirs).filter((spec) => !exported.has(spec))
    expect(unexported).toEqual([])
  })
})
