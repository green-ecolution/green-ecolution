import { describe, it, expect, vi } from 'vitest'
import { QueryClient } from '@tanstack/react-query'
import type { UserResponse } from '@green-ecolution/backend-client'
import type { ModuleManifest } from '../modules/types'

vi.mock('./auth/runtimeConfig', () => ({ readAuthBypass: () => false }))
vi.mock('../modules/registry', () => ({
  moduleManifests: [{ key: 'beta' }] as ModuleManifest[],
}))

const { entityRoutes, listRoute } = await import('./entityRoutes')
const { ForbiddenError } = await import('./router')
const { ModuleInactiveError } = await import('../modules/moduleRoute')

const me = (permissions: string[]) =>
  ({
    roles: [
      {
        id: 'role-1',
        name: 'Rolle',
        description: '',
        organizationId: null,
        permissions,
        createdAt: '2026-07-27T00:00:00Z',
      },
    ],
  }) as unknown as UserResponse

const contextWith = (permissions: string[], activeModules: string[] = ['beta']) => {
  const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } })
  queryClient.setQueryData(['users', 'me'], me(permissions))
  queryClient.setQueryData(['modules'], {
    modules: [{ key: 'beta', kind: 'task' }],
    organizations: [{ organizationId: 'a', active: activeModules }],
  })
  return { context: { queryClient } }
}

interface Vehicle {
  id: string
  plate: string
}

const config = {
  resource: 'vehicle',
  crumbs: {
    list: 'navigation:crumb.vehicles',
    create: 'navigation:crumb.vehicleNew',
    edit: 'navigation:crumb.vehicleEdit',
  },
  entity: {
    key: 'vehicle',
    query: (id: string) => ({ queryKey: ['vehicle', id], queryFn: () => ({ id, plate: 'FL-1' }) }),
    idParam: 'vehicleId',
    title: (vehicle: Vehicle) => ({
      titleKey: 'vehicle:detail.title' as const,
      params: { numberPlate: vehicle.plate },
    }),
    notFound: {
      entityName: { key: 'vehicle:entity.name' as const },
      backTo: '/vehicles',
      backLabel: { key: 'vehicle:detail.notFoundBackLabel' as const },
    },
  },
} as const

const crumbOf = async (options: { loader: () => unknown }) =>
  (await options.loader()) as { crumb: { titleKey: string } }

describe('entityRoutes', () => {
  it('guards the root with the read permission and names the list crumb', async () => {
    const root = entityRoutes<Vehicle, 'vehicle'>(config).root()

    await expect(root.beforeLoad(contextWith(['vehicle:read']))).resolves.toBeUndefined()
    await expect(root.beforeLoad(contextWith(['sensor:read']))).rejects.toThrow(ForbiddenError)
    expect((await crumbOf(root)).crumb.titleKey).toBe('navigation:crumb.vehicles')
  })

  it('wraps the root in the module guard when a module is given', async () => {
    const root = entityRoutes<Vehicle, 'vehicle'>({ ...config, module: 'beta' }).root()

    await expect(root.beforeLoad(contextWith(['vehicle:read']))).resolves.toBeUndefined()
    await expect(root.beforeLoad(contextWith(['vehicle:read'], []))).rejects.toThrow(
      ModuleInactiveError,
    )
    await expect(root.beforeLoad(contextWith([], ['beta']))).rejects.toThrow(ForbiddenError)
  })

  it('wraps create and edit in the module guard when a module is given', async () => {
    const routes = entityRoutes<Vehicle, 'vehicle'>({ ...config, module: 'beta' })
    const create = routes.create()
    const edit = routes.edit()

    await expect(create.beforeLoad(contextWith(['vehicle:create']))).resolves.toBeUndefined()
    await expect(create.beforeLoad(contextWith(['vehicle:create'], []))).rejects.toThrow(
      ModuleInactiveError,
    )
    await expect(edit.beforeLoad(contextWith(['vehicle:update']))).resolves.toBeUndefined()
    await expect(edit.beforeLoad(contextWith(['vehicle:update'], []))).rejects.toThrow(
      ModuleInactiveError,
    )
  })

  it('requires create for the create route and update for the edit route', async () => {
    const routes = entityRoutes<Vehicle, 'vehicle'>(config)
    const create = routes.create()
    const edit = routes.edit()

    await expect(create.beforeLoad(contextWith(['vehicle:create']))).resolves.toBeUndefined()
    await expect(create.beforeLoad(contextWith(['vehicle:update']))).rejects.toThrow(ForbiddenError)
    await expect(edit.beforeLoad(contextWith(['vehicle:update']))).resolves.toBeUndefined()
    await expect(edit.beforeLoad(contextWith(['vehicle:create']))).rejects.toThrow(ForbiddenError)
    expect((await crumbOf(create)).crumb.titleKey).toBe('navigation:crumb.vehicleNew')
    expect((await crumbOf(edit)).crumb.titleKey).toBe('navigation:crumb.vehicleEdit')
  })

  it('fails loudly when a create route is requested without its crumb', () => {
    const routes = entityRoutes<Vehicle, 'vehicle'>({
      ...config,
      crumbs: { list: config.crumbs.list },
    })

    expect(() => routes.create()).toThrow()
    expect(() => routes.edit()).toThrow()
  })

  it('loads the entity under its key together with the crumb', async () => {
    const queryClient = new QueryClient()
    const entity = entityRoutes<Vehicle, 'vehicle'>(config).entity()

    const data = await entity.loader({
      context: { queryClient },
      params: { vehicleId: 'v1' },
    })

    expect(data.vehicle).toEqual({ id: 'v1', plate: 'FL-1' })
    expect(data.crumb).toEqual({
      titleKey: 'vehicle:detail.title',
      params: { numberPlate: 'FL-1' },
    })
  })
})

describe('listRoute', () => {
  const route = listRoute({
    validateSearch: (input: unknown) => ({ page: Number((input as { page?: number }).page ?? 1) }),
    query: (search) => ({ queryKey: ['list', search.page], queryFn: () => [] }),
    label: 'list',
    pending: { key: 'vehicle:list.loadingLabel' },
  })

  it('validates the search and hands the whole search on as loader deps', () => {
    expect(route.validateSearch({ page: 3 })).toEqual({ page: 3 })
    expect(route.loaderDeps({ search: { page: 2 } })).toEqual({ page: 2 })
  })

  it('prefetches the query of the deps', () => {
    const queryClient = new QueryClient()
    const prefetchQuery = vi.spyOn(queryClient, 'prefetchQuery').mockResolvedValue()

    route.loader({ deps: { page: 4 }, context: { queryClient } })

    expect(prefetchQuery).toHaveBeenCalledWith(expect.objectContaining({ queryKey: ['list', 4] }))
  })
})
