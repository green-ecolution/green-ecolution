import type { UiCatalog } from '@green-ecolution/ui'

/**
 * Every contributor of translation catalogs, keyed by who ships them. The host
 * adds its core catalogs and each module its own by augmenting this interface,
 * so their keys stay checked at compile time without anyone naming the other.
 */
export interface Catalogs {
  ui: { ui: UiCatalog }
}

type UnionToIntersection<U> = (U extends unknown ? (member: U) => void : never) extends (
  member: infer I,
) => void
  ? I
  : never

export type CatalogResources = UnionToIntersection<Catalogs[keyof Catalogs]>

// Here rather than in the host's i18next.d.ts so the standalone kit program sees it
// too: the v27 interpolation checks parse `{{var}}`, but the catalogs use `{var}`.
declare module 'i18next' {
  interface CustomTypeOptions {
    strictInterpolationChecks: false
  }
}
