// The core surface of a module is the kit; the app and other module packages are off limits.
const appAlias = {
  group: ['@/*'],
  message: 'The app is not part of the module surface; use @green-ecolution/module-kit.',
}

const escape = (name) => name.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')

// buildsOn: the inventory package a task builds on; only its public surface is allowed.
// A regex, because a gitignore-style negation cannot re-include a child of an excluded package.
export function moduleImportRules(ownPackage, { buildsOn } = {}) {
  const allowed = [
    '@green-ecolution/module-kit(/.*)?',
    `${escape(ownPackage)}(/.*)?`,
    ...(buildsOn ? [`${escape(buildsOn)}/public`] : []),
  ]
  return {
    files: ['src/**/*.{ts,tsx}'],
    rules: {
      'no-restricted-imports': [
        'error',
        {
          patterns: [
            appAlias,
            {
              regex: `^(?!(${allowed.join('|')})$)@green-ecolution/module-`,
              message: 'A module does not import another module package.',
            },
          ],
        },
      ],
    },
  }
}

export const kitImportRules = {
  files: ['src/**/*.{ts,tsx}'],
  rules: {
    'no-restricted-imports': [
      'error',
      {
        patterns: [
          appAlias,
          {
            group: [
              '@green-ecolution/module-*',
              '!@green-ecolution/module-kit',
              '!@green-ecolution/module-kit/**',
            ],
            message: 'The kit knows no module.',
          },
        ],
      },
    ],
  },
}
