// The core surface of a module is the kit; the app and other module packages are off limits.
const appAlias = {
  group: ['@/*'],
  message: 'The app is not part of the module surface; use @green-ecolution/module-kit.',
}

export function moduleImportRules(ownPackage) {
  return {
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
                `!${ownPackage}`,
                `!${ownPackage}/**`,
              ],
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
