import type { ModuleResource } from '@green-ecolution/module-kit/modules/types'

declare module '@green-ecolution/module-kit/lib/auth/permissions' {
  interface ModuleResourceKeys {
    waste_bin: true
  }
}

export const binsResources: readonly ModuleResource[] = [
  {
    key: 'waste_bin',
    area: 'operations',
    textsKey: 'bins:settings.permission.resource.waste_bin',
  },
]
