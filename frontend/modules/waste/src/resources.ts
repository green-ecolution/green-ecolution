import type { ModuleResource } from '@green-ecolution/module-kit/modules/types'

declare module '@green-ecolution/module-kit/lib/auth/permissions' {
  interface ModuleResourceKeys {
    collection_plan: true
  }
}

export const wasteResources: readonly ModuleResource[] = [
  {
    key: 'collection_plan',
    area: 'operations',
    textsKey: 'waste:settings.permission.resource.collection_plan',
  },
]
