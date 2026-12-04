// Served by the host build (the app's `moduleRegistry` Vite plugin), which decides the modules.
declare module 'virtual:module-manifests' {
  import type { ModuleManifest } from '@green-ecolution/module-kit/modules/types'
  const manifests: readonly ModuleManifest[]
  export default manifests
}
