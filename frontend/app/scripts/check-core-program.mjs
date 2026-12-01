// Fails when the core type-check program (tsconfig.core.json) reaches into a module package.
import { execFileSync } from 'node:child_process'
import path from 'node:path'

const appRoot = path.resolve(import.meta.dirname, '..')
const modulesDir = path.resolve(appRoot, '../modules') + path.sep

const files = execFileSync('pnpm', ['exec', 'tsc', '-p', 'tsconfig.core.json', '--listFilesOnly'], {
  cwd: appRoot,
  encoding: 'utf8',
  // The default of 1 MiB is within reach of a few thousand absolute pnpm paths.
  maxBuffer: 64 * 1024 * 1024,
})
  .split('\n')
  .map((line) => line.trim())
  .filter((line) => line !== '')

const offenders = files.filter((file) => path.resolve(appRoot, file).startsWith(modulesDir))

if (offenders.length > 0) {
  console.error(`The core program loads ${offenders.length} module file(s):`)
  for (const file of offenders) console.error(`  ${path.relative(appRoot, file)}`)
  process.exit(1)
}
console.log(`Core program: ${files.length} files, none from a module package.`)
