/* eslint-disable @typescript-eslint/ban-ts-comment */
// @ts-nocheck - ad-hoc routes are not part of the generated route tree
import { describe, it, expect } from 'vitest'
import { render, screen, waitFor } from '@testing-library/react'
import {
  createRootRoute,
  createRoute,
  createRouter,
  createMemoryHistory,
  RouterProvider,
  Outlet,
} from '@tanstack/react-router'
import { useBreadcrumbs } from './useBreadcrumb'

function BreadcrumbList() {
  const breadcrumbs = useBreadcrumbs()
  return (
    <ul>
      {breadcrumbs.map((crumb) => (
        <li key={crumb.path}>{crumb.title}</li>
      ))}
    </ul>
  )
}

const renderBreadcrumbs = () => {
  const rootRoute = createRootRoute({ component: () => <Outlet /> })
  const thingsRoute = createRoute({
    getParentRoute: () => rootRoute,
    path: 'things',
    loader: () => ({ crumb: { titleKey: 'vehicles' } }),
    component: () => <Outlet />,
  })
  const thingDetailRoute = createRoute({
    getParentRoute: () => thingsRoute,
    path: '$thingId',
    loader: () => ({ crumb: { title: 'Eiche #1234' } }),
    component: () => <BreadcrumbList />,
  })
  const router = createRouter({
    routeTree: rootRoute.addChildren([thingsRoute.addChildren([thingDetailRoute])]),
    history: createMemoryHistory({ initialEntries: ['/things/1234'] }),
  })

  return render(<RouterProvider router={router} />)
}

const renderEntityBreadcrumb = () => {
  const rootRoute = createRootRoute({ component: () => <Outlet /> })
  const thingsRoute = createRoute({
    getParentRoute: () => rootRoute,
    path: 'things',
    loader: () => ({ crumb: { titleKey: 'vehicles' } }),
    component: () => <Outlet />,
  })
  const thingDetailRoute = createRoute({
    getParentRoute: () => thingsRoute,
    path: '$thingId',
    loader: () => ({
      crumb: { titleKey: 'probe:detail.title', params: { number: 1234 } },
    }),
    component: () => <BreadcrumbList />,
  })
  const router = createRouter({
    routeTree: rootRoute.addChildren([thingsRoute.addChildren([thingDetailRoute])]),
    history: createMemoryHistory({ initialEntries: ['/things/1234'] }),
  })

  return render(<RouterProvider router={router} />)
}

describe('useBreadcrumbs', () => {
  it('resolves a titleKey crumb through the navigation catalog', async () => {
    renderBreadcrumbs()

    await waitFor(() => {
      expect(screen.getByText('Fahrzeuge')).toBeInTheDocument()
    })
  })

  it('passes a literal title crumb through unchanged', async () => {
    renderBreadcrumbs()

    await waitFor(() => {
      expect(screen.getByText('Eiche #1234')).toBeInTheDocument()
    })
  })

  it('resolves a fully-qualified titleKey crumb with interpolation params, reactively', async () => {
    renderEntityBreadcrumb()

    await waitFor(() => {
      expect(screen.getByText('Ding: 1234')).toBeInTheDocument()
    })
  })
})
