/// <reference types="node" />
import { createRequire } from 'node:module'
import fs from 'node:fs'
import path from 'node:path'

const APP_ROOT = path.resolve(import.meta.dirname, '../..')
const SITE_CSS = path.join(APP_ROOT, 'src/css/site.css')

const SHARED = [
  'react',
  'react-i18next',
  'i18next',
  '@tanstack/react-router',
  '@tanstack/react-query',
  'react-hook-form',
  'zustand',
  'maplibre-gl',
  'recharts',
  'three',
  '@react-three/fiber',
  'vitest',
]

// ESM-only packages (maplibre-gl) have no CommonJS entry, so compare the package directories.
const packageDir = (req: NodeJS.Require, name: string) => {
  const dir = req.resolve
    .paths(name)!
    .map((base) => path.join(base, name))
    .find((candidate) => fs.existsSync(candidate))
  return dir && fs.realpathSync(dir)
}

/**
 * A second copy of react-i18next or vitest would leave translations empty in
 * tests, so a module package must resolve the shared libraries to the app's.
 * A library the module does not use cannot be duplicated and is left out.
 */
export function sharedLibraries(
  moduleRoot: string,
): { name: string; dir: string; appDir: string }[] {
  const fromApp = createRequire(path.join(APP_ROOT, 'package.json'))
  const fromModule = createRequire(path.join(moduleRoot, 'package.json'))
  return SHARED.flatMap((name) => {
    const dir = packageDir(fromModule, name)
    return dir ? [{ name, dir, appDir: packageDir(fromApp, name) ?? '' }] : []
  })
}

/** Tailwind only sees the classes of a package outside the app through an `@source` of site.css. */
export function scannedByTailwind(moduleRoot: string): boolean {
  const css = fs.readFileSync(SITE_CSS, 'utf8')
  const sample = path.join(moduleRoot, 'src/components/Sample.tsx')
  return [...css.matchAll(/@source\s+["']([^"']+)["']/g)]
    .map(([, glob]) => path.resolve(path.dirname(SITE_CSS), glob))
    .some((glob) => path.matchesGlob(sample, glob))
}
