/* eslint-disable @typescript-eslint/ban-ts-comment */
// @ts-nocheck - ad-hoc routes are not part of the generated route tree
import { describe, it, expect } from 'vitest'
import { render, screen, waitFor } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import {
  createRootRoute,
  createRoute,
  createRouter,
  createMemoryHistory,
  RouterProvider,
  Outlet,
} from '@tanstack/react-router'
import { useListSearch } from './useListSearch'

interface Shown {
  q?: string
  statuses?: string[]
  page: number
}

const setup = (initial: string) => {
  const rootRoute = createRootRoute({ component: () => <Outlet /> })
  const listRoute = createRoute({
    getParentRoute: () => rootRoute,
    path: '/',
    validateSearch: (raw: Record<string, unknown>) => ({
      ...raw,
      page: Number(raw.page ?? 1),
    }),
    component: function ListProbe() {
      const { search, patch, setQuery, setValues } = useListSearch<Shown>(listRoute)
      return (
        <div>
          <output data-testid="search">{JSON.stringify(search)}</output>
          <button onClick={() => patch({ fillState: 'full' })}>patch</button>
          <button onClick={() => setQuery('ab')}>query</button>
          <button onClick={() => setQuery('')}>clear</button>
          <button onClick={() => setValues('statuses', [])}>empty</button>
        </div>
      )
    },
  })
  const history = createMemoryHistory({ initialEntries: [initial] })
  const router = createRouter({ routeTree: rootRoute.addChildren([listRoute]), history })
  render(<RouterProvider router={router} />)
  return { history }
}

const shown = () => JSON.parse(screen.getByTestId('search').textContent ?? '{}') as Shown

describe('useListSearch', () => {
  it('resets the page and pushes a history entry on patch', async () => {
    const { history } = setup('/?page=3')
    const before = history.length
    await userEvent.click(await screen.findByRole('button', { name: 'patch' }))

    await waitFor(() => expect(shown()).toMatchObject({ page: 1, fillState: 'full' }))
    expect(history.length).toBe(before + 1)
  })

  it('replaces the history entry for a query change', async () => {
    const { history } = setup('/?page=3')
    const before = history.length
    await userEvent.click(await screen.findByRole('button', { name: 'query' }))

    await waitFor(() => expect(shown()).toMatchObject({ page: 1, q: 'ab' }))
    expect(history.length).toBe(before)
  })

  it('drops q for an empty query', async () => {
    setup('/?q=ab')
    await userEvent.click(await screen.findByRole('button', { name: 'clear' }))

    await waitFor(() => expect(shown().q).toBeUndefined())
  })

  it('drops the key for an empty value list', async () => {
    setup('/?statuses=a')
    await userEvent.click(await screen.findByRole('button', { name: 'empty' }))

    await waitFor(() => expect(shown().statuses).toBeUndefined())
  })
})
