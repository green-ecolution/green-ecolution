import { describe, expect, it, vi } from 'vitest'
import { render, screen } from '@testing-library/react'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { createMemoryHistory, createRouter, Outlet, RouterProvider } from '@tanstack/react-router'
import {
  AuthSessionContext,
  type AuthSessionContextValue,
} from '@green-ecolution/module-kit/lib/auth/authSessionContext'
import { routeTree } from '@/routeTree.gen'
import NotFound from '@/components/layout/NotFound'

// The shell needs a signed-in session; only the page below it matters here.
vi.mock('@/App', () => ({ default: () => <Outlet /> }))
vi.mock('@tanstack/react-query-devtools', () => ({ ReactQueryDevtools: () => null }))
vi.mock('@tanstack/react-router-devtools', () => ({ TanStackRouterDevtools: () => null }))

// Paths that moved under their module key; there are no redirects, so a bookmark ends here.
const STALE_PATHS = [
  '/treecluster',
  '/treecluster/0b7f3f9e-5d5c-4a8e-9a49-3c4bb0a5d1f2',
  '/evaluations',
]

const routerAt = (path: string) =>
  createRouter({
    routeTree,
    history: createMemoryHistory({ initialEntries: [path] }),
    context: { queryClient: new QueryClient(), auth: {} as never },
    // As in main.tsx.
    defaultNotFoundComponent: () => <NotFound />,
  })

describe('stale bookmarks of moved module pages', () => {
  it.each(STALE_PATHS)('%s matches no route', (path) => {
    const [, , found] = routerAt('/').getMatchedRoutes(path)

    expect(found).toBeUndefined()
  })

  it('shows the not-found page for /treecluster/<uuid>', async () => {
    const router = routerAt(STALE_PATHS[1])
    render(
      <QueryClientProvider client={new QueryClient()}>
        <AuthSessionContext value={{ isAuthenticated: true } as AuthSessionContextValue}>
          <RouterProvider router={router} />
        </AuthSessionContext>
      </QueryClientProvider>,
    )

    expect(
      await screen.findByRole('heading', { name: 'Die Seite konnte nicht gefunden werden.' }),
    ).toBeInTheDocument()
  })
})
