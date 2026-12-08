import app from '../../app/eslint.config.js'
import { moduleImportRules } from '../../packages/module-kit/eslint.rules.js'

export default [
  ...app,
  moduleImportRules('@green-ecolution/module-irrigation', {
    buildsOn: '@green-ecolution/module-trees',
  }),
]
