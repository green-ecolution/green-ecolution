declare module '*.css'
declare module '@splidejs/react-splide/css'

declare module 'virtual:module-manifests' {
  import type { ModuleManifest } from '@/modules/types'
  const manifests: readonly ModuleManifest[]
  export default manifests
}
