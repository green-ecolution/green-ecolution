import type { ComponentType } from 'react'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { screen, waitFor } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { QueryClient } from '@tanstack/react-query'
import type { z } from 'zod'
import { modulesQuery } from '@green-ecolution/module-kit/api/queries'
import { server } from '@green-ecolution/module-kit/testing/mocks/server'
import type { Permissions } from '@green-ecolution/module-kit/lib/auth/permissions'
import { renderInRouter } from '@green-ecolution/module-kit/testing/router'
import { binHandlers, listRequests } from '../../../testing/bins'
import { activateModules, answerChoreStates } from '../../../testing/probeTask'

type Search = Record<string, unknown>
interface SearchUpdate {
  search: (prev: Search) => Search
  replace?: boolean
}

const { searchMock, navigate } = vi.hoisted(() => {
  const searchMock: { current: Search } = { current: { page: 1 } }
  return { searchMock, navigate: vi.fn((_: unknown) => Promise.resolve()) }
})

// The page reads search and navigation from its own route; the generated
// route tree is not loaded here, so the route object hands back test doubles.
vi.mock('@tanstack/react-router', async () => {
  const actual =
    await vi.importActual<typeof import('@tanstack/react-router')>('@tanstack/react-router')
  return {
    ...actual,
    getRouteApi: () => ({ useSearch: () => searchMock.current, useNavigate: () => navigate }),
    createFileRoute: () => (options: Record<string, unknown>) => ({
      options,
      useSearch: () => searchMock.current,
      useNavigate: () => navigate,
    }),
  }
})

// The real session needs OIDC settings the test environment does not have.
vi.mock('@green-ecolution/module-kit/lib/auth/session', () => ({
  getAuthSession: () => ({ getAccessToken: () => Promise.resolve(null) }),
}))

vi.mock('@green-ecolution/module-kit/modules/registry', async () => {
  const { probeBinTask } = await import('../../../testing/probeTask')
  return {
    sortManifests: (manifests: unknown[]) => manifests,
    moduleManifests: [probeBinTask()],
  }
})

const permissions = vi.fn((): Permissions => new Set<string>())
vi.mock('@green-ecolution/module-kit/lib/auth/usePermissions', () => ({
  usePermissions: () => permissions(),
}))

const { Route } = await import('./index')
const Bins = Route.options.component as ComponentType

const parseSearch = (input: Search) =>
  (Route.options.validateSearch as unknown as z.ZodType<Search>).parse(input)

const lastSearchUpdate = (prev: Search) => {
  const call = navigate.mock.lastCall?.[0] as SearchUpdate
  return call.search(prev)
}

describe('/bins list', { timeout: 20_000 }, () => {
  beforeEach(() => {
    navigate.mockClear()
    listRequests.length = 0
    searchMock.current = { page: 1 }
    permissions.mockReturnValue(new Set(['waste_bin:read']))
    server.use(...binHandlers)
    activateModules()
  })

  it('renders a card per bin', async () => {
    renderInRouter(<Bins />)
    expect(await screen.findByText('B-0042')).toBeInTheDocument()
    expect(screen.getByText('B-0043')).toBeInTheDocument()
  })

  it('a_list_without_waste_shows_no_fill_badge_and_no_filter', async () => {
    const stateRequests = answerChoreStates(() => ({}))
    renderInRouter(<Bins />)
    await screen.findByText('B-0042')

    expect(screen.queryByText(/chore:/)).not.toBeInTheDocument()
    expect(screen.queryByRole('button', { name: /Status der Aufgabe/ })).not.toBeInTheDocument()
    expect(stateRequests).toEqual([])
  })

  it('a_list_with_the_probe_task_shows_its_badge_and_sends_its_filter', async () => {
    activateModules('chore')
    answerChoreStates((ids) => Object.fromEntries(ids.map((id) => [id, { status: 'late' }])))
    searchMock.current = { page: 1, 'chore.status': ['late'] }
    const user = userEvent.setup()
    renderInRouter(<Bins />)

    expect(await screen.findAllByText('chore:late')).toHaveLength(2)
    await waitFor(() =>
      expect(listRequests.some((params) => params.getAll('chore.status').join() === 'late')).toBe(
        true,
      ),
    )

    await user.click(screen.getByRole('button', { name: /Status der Aufgabe/ }))
    await user.click(await screen.findByRole('option', { name: /In Ordnung/ }))
    await waitFor(() => expect(navigate).toHaveBeenCalled())
    expect(lastSearchUpdate({ page: 3 })).toEqual({
      page: 1,
      'chore.status': ['late', 'ok'],
    })
  })

  describe('with a filter key in the URL', () => {
    const search = { page: 1, 'chore.status': ['late'] }
    const dotted = (params: URLSearchParams) =>
      [...params.keys()].filter((key) => key.includes('.'))

    // The loader runs after the module guard, which has put the modules into the cache.
    const runLoader = async () => {
      const queryClient = new QueryClient()
      await queryClient.fetchQuery(modulesQuery())
      const loader = Route.options.loader as (ctx: {
        deps: Search
        context: { queryClient: QueryClient }
      }) => void
      loader({ deps: parseSearch(search), context: { queryClient } })
      await waitFor(() => expect(listRequests.length).toBeGreaterThan(0))
    }

    it('the_inactive_task_sends_no_dotted_parameter_from_the_loader_or_the_list', async () => {
      searchMock.current = search
      await runLoader()
      renderInRouter(<Bins />)
      await screen.findByText('B-0042')

      expect(listRequests.length).toBeGreaterThanOrEqual(1)
      expect(listRequests.flatMap(dotted)).toEqual([])
    })

    it('the_active_task_filter_goes_out_from_the_loader_as_from_the_list', async () => {
      activateModules('chore')
      await runLoader()

      expect(listRequests.map((params) => params.getAll('chore.status').join())).toContain('late')
    })
  })

  it('writes the search term to the URL', async () => {
    const user = userEvent.setup()
    renderInRouter(<Bins />)
    await screen.findByText('B-0042')

    await user.type(screen.getByRole('searchbox', { name: /Behälter suchen/ }), '42')

    await waitFor(() => expect(lastSearchUpdate({ page: 2 })).toEqual({ page: 1, q: '42' }))
  })

  it('narrows the list by the search term in the URL', async () => {
    searchMock.current = { page: 1, q: '42' }
    renderInRouter(<Bins />)
    // The match is highlighted, so the number is split into several nodes.
    expect(await screen.findByRole('link', { name: /B-0042/ })).toBeInTheDocument()
    expect(screen.queryByRole('link', { name: /B-0043/ })).not.toBeInTheDocument()
  })

  it('offers creating a bin only with waste_bin:create', async () => {
    const { unmount } = renderInRouter(<Bins />)
    await screen.findByText('B-0042')
    expect(screen.queryByRole('link', { name: /Neuen Behälter erfassen/ })).not.toBeInTheDocument()
    unmount()

    permissions.mockReturnValue(new Set(['waste_bin:read', 'waste_bin:create']))
    renderInRouter(<Bins />)
    expect(await screen.findByRole('link', { name: /Neuen Behälter erfassen/ })).toHaveAttribute(
      'href',
      '/bins/new',
    )
  })

  it('shows the filtered empty state with a reset', async () => {
    searchMock.current = { page: 1, q: 'nichts' }
    const user = userEvent.setup()
    renderInRouter(<Bins />)

    expect(await screen.findByText('Kein Behälter passt zu diesen Filtern.')).toBeInTheDocument()
    await user.click(screen.getAllByRole('button', { name: /Filter zurücksetzen/ })[0])
    expect(lastSearchUpdate({ page: 1, q: 'nichts' })).toEqual({ page: 1, q: undefined })
  })

  it('keeps the filters of tasks in the URL and defaults the page', () => {
    expect(parseSearch({ 'waste.fill_state': ['full'] })).toMatchObject({
      page: 1,
      'waste.fill_state': ['full'],
    })
    expect(parseSearch({ page: 'x' }).page).toBe(1)
  })
})
