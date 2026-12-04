import type { CatalogResources } from './catalogs'

/** Keys under `navigation:crumb.*`, the only titles a route loader may name. */
export type NavigationCrumbKey = CatalogResources extends { navigation: { crumb: infer Crumbs } }
  ? keyof Crumbs & string
  : string
