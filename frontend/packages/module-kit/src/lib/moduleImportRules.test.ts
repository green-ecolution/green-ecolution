import { describe, expect, it } from 'vitest'
import { Linter } from 'eslint'
import { moduleImportRules } from '../../eslint.rules.js'

const own = '@green-ecolution/module-chore'
const buildsOn = '@green-ecolution/module-stock'

const restricted = (config: object, specifier: string) => {
  const linter = new Linter({ configType: 'flat' })
  const messages = linter.verify(`import x from '${specifier}'\nexport { x }\n`, [config], {
    filename: 'src/probe.ts',
  })
  return messages.some(({ ruleId }) => ruleId === 'no-restricted-imports')
}

describe('moduleImportRules', () => {
  const config = moduleImportRules(own, { buildsOn })

  it.each([
    `${buildsOn}/public`,
    '@green-ecolution/module-kit',
    '@green-ecolution/module-kit/modules/types',
    own,
    `${own}/src/api/states`,
  ])('allows %s', (specifier) => {
    expect(restricted(config, specifier)).toBe(false)
  })

  it.each([
    buildsOn,
    `${buildsOn}/public/x`,
    `${buildsOn}/src/api/queries`,
    '@green-ecolution/module-other/public',
    '@green-ecolution/module-kitchen',
    '@/lib/utils',
  ])('rejects %s', (specifier) => {
    expect(restricted(config, specifier)).toBe(true)
  })

  it('rejects the inventory without buildsOn', () => {
    expect(restricted(moduleImportRules(own), `${buildsOn}/public`)).toBe(true)
  })
})
