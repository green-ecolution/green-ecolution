// Fails when the kit's own type-check program reaches into the app or a module package.
import { execFileSync } from 'node:child_process'
import path from 'node:path'

const kitRoot = path.resolve(import.meta.dirname, '..')
const frontend = path.resolve(kitRoot, '../..')
const forbidden = [path.join(frontend, 'app') + path.sep, path.join(frontend, 'modules') + path.sep]

const files = execFileSync(
  'pnpm',
  ['exec', 'tsc', '-p', 'tsconfig.standalone.json', '--listFilesOnly'],
  {
    cwd: kitRoot,
    encoding: 'utf8',
    maxBuffer: 64 * 1024 * 1024,
  },
)
  .split('\n')
  .map((line) => line.trim())
  .filter((line) => line !== '')

const offenders = files.filter((file) => {
  const resolved = path.resolve(kitRoot, file)
  return forbidden.some((dir) => resolved.startsWith(dir))
})

if (offenders.length > 0) {
  console.error(`The module-kit program loads ${offenders.length} app or module file(s):`)
  for (const file of offenders) console.error(`  ${path.relative(kitRoot, file)}`)
  process.exit(1)
}
console.log(`Module-kit program: ${files.length} files, none from the app or a module package.`)
