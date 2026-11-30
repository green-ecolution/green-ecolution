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

import Breadcrumb from './Breadcrumb'

const renderBreadcrumb = () => {
  const rootRoute = createRootRoute({ component: () => <Outlet /> })
  const thingsRoute = createRoute({
    getParentRoute: () => rootRoute,
    path: 'things',
    loader: () => ({ crumb: { title: 'Bäume' } }),
    component: () => <Outlet />,
  })
  const thingDetailRoute = createRoute({
    getParentRoute: () => thingsRoute,
    path: '$thingId',
    loader: () => ({ crumb: { title: 'Ding #1234' } }),
    component: () => <Breadcrumb />,
  })
  const router = createRouter({
    routeTree: rootRoute.addChildren([thingsRoute.addChildren([thingDetailRoute])]),
    history: createMemoryHistory({ initialEntries: ['/things/1234'] }),
  })

  return render(<RouterProvider router={router} />)
}

describe('Breadcrumb', () => {
  it('renders the whole trail', async () => {
    renderBreadcrumb()

    await waitFor(() => {
      expect(screen.getByText('Dashboard')).toBeInTheDocument()
    })
    expect(screen.getByText('Bäume')).toBeInTheDocument()
    expect(screen.getByText('Ding #1234')).toBeInTheDocument()
  })

  it('keeps separators as siblings so the list stays valid HTML', async () => {
    const { container } = renderBreadcrumb()

    await waitFor(() => {
      expect(screen.getByText('Ding #1234')).toBeInTheDocument()
    })

    expect(container.querySelectorAll('li li')).toHaveLength(0)

    const list = container.querySelector('ol')
    const separators = list.querySelectorAll(':scope > li[role="presentation"]')
    expect(separators).toHaveLength(2)
  })
})
