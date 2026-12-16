import type { AnyValidator, ResolveValidatorOutput } from '@tanstack/react-router'
import type { FetchQueryOptions, QueryClient, QueryKey } from '@tanstack/react-query'
import type { ParseKeys } from 'i18next'
import type { AllNamespaces } from './i18n/languages'
import type { LocalizedText } from './i18n/localizedText'
import type { Resource } from './auth/permissions'
import {
  entityRoute,
  guardedRoute,
  pendingLoading,
  prefetch,
  qualifiedCrumbRoute,
  type EntityRouteOptions,
} from './router'

interface EntityRoutesConfig<TEntity, TKey extends string> {
  resource: Resource
  crumbs: {
    list: ParseKeys<AllNamespaces>
    create?: ParseKeys<AllNamespaces>
    edit?: ParseKeys<AllNamespaces>
  }
  entity: EntityRouteOptions<TEntity, TKey>
}

const requireCrumb = (crumb: ParseKeys<AllNamespaces> | undefined, route: string) => {
  if (!crumb) throw new Error(`entityRoutes: no ${route} crumb configured`)
  return crumb
}

/**
 * Route options for one entity's layout, detail, create and edit routes. A module's
 * routes need no module guard here: the branch layout of the module key holds it.
 */
export const entityRoutes = <TEntity, TKey extends string>({
  resource,
  crumbs,
  entity,
}: EntityRoutesConfig<TEntity, TKey>) => ({
  root: () => guardedRoute([`${resource}:read`], qualifiedCrumbRoute(crumbs.list)),
  entity: () => entityRoute(entity),
  create: () =>
    guardedRoute(
      [`${resource}:create`],
      qualifiedCrumbRoute(requireCrumb(crumbs.create, 'create')),
    ),
  edit: () =>
    guardedRoute([`${resource}:update`], qualifiedCrumbRoute(requireCrumb(crumbs.edit, 'edit'))),
})

interface ListRouteConfig<
  TValidator extends AnyValidator,
  TQueryFnData,
  TError,
  TData,
  TQueryKey extends QueryKey,
> {
  validateSearch: TValidator
  query: (
    search: ResolveValidatorOutput<TValidator>,
    queryClient: QueryClient,
  ) => FetchQueryOptions<TQueryFnData, TError, TData, TQueryKey>
  /** Query name for the prefetch failure log. */
  label: string
  pending: LocalizedText
}

/** Route options for a list index: validated search, pending view and a search-keyed prefetch. */
export const listRoute = <
  TValidator extends AnyValidator,
  TQueryFnData,
  TError,
  TData,
  TQueryKey extends QueryKey,
>({
  validateSearch,
  query,
  label,
  pending,
}: ListRouteConfig<TValidator, TQueryFnData, TError, TData, TQueryKey>) => ({
  validateSearch,
  pendingComponent: pendingLoading(pending),
  loaderDeps: ({ search }: { search: ResolveValidatorOutput<TValidator> }) => search,
  loader: ({
    deps,
    context: { queryClient },
  }: {
    deps: ResolveValidatorOutput<TValidator>
    context: { queryClient: QueryClient }
  }) => {
    prefetch(queryClient, query(deps, queryClient), label)
  },
})
