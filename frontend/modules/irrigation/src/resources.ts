import { CORE_RESOURCES, readPermissionsOf } from '@green-ecolution/module-kit/lib/auth/permissions'
import type { ModuleResource } from '@green-ecolution/module-kit/modules/types'

declare module '@green-ecolution/module-kit/lib/auth/permissions' {
  interface ModuleResourceKeys {
    tree_cluster: true
    watering_plan: true
  }
}

export const irrigationResources: readonly ModuleResource[] = [
  {
    key: 'tree_cluster',
    area: 'greenspaces',
    textsKey: 'irrigation:settings.permission.resource.tree_cluster',
  },
  {
    key: 'watering_plan',
    area: 'operations',
    textsKey: 'irrigation:settings.permission.resource.watering_plan',
  },
]

/**
 * The evaluation spans core, tree and irrigation data, so any read right of them opens it.
 * `tree` is the trees resource, spelled out because the manifest may not import trees statically.
 */
export const EVALUATION_READ = readPermissionsOf([
  ...CORE_RESOURCES,
  'tree',
  ...irrigationResources.map(({ key }) => key),
])
