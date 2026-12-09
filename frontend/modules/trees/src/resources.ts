import type { ModuleResource } from '@green-ecolution/module-kit/modules/types'

declare module '@green-ecolution/module-kit/lib/auth/permissions' {
  interface ModuleResourceKeys {
    tree: true
  }
}

export const treesResources: readonly ModuleResource[] = [
  {
    key: 'tree',
    area: 'greenspaces',
    textsKey: 'trees:settings.permission.resource.tree',
  },
]
