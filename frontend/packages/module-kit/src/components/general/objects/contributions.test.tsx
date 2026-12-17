import { Suspense, useState } from 'react'
import {
  createRootRoute,
  createRouter,
  createMemoryHistory,
  RouterProvider,
} from '@tanstack/react-router'
import { describe, expect, it, vi } from 'vitest'
import { http, HttpResponse } from 'msw'
import { QueryClient, QueryClientProvider, useQuery } from '@tanstack/react-query'
import type { Map as MaplibreMap } from 'maplibre-gl'
import { renderHookWithClient, render, screen, userEvent, waitFor } from '../../../testing/utils'
import { server } from '../../../testing/mocks/server'
import { API_BASE } from '../../../testing/api'

vi.stubEnv('VITE_AUTH_BYPASS', 'true')

vi.mock('../Pagination', () => ({ default: () => <nav data-testid="pagination" /> }))
vi.mock('../../../modules/registry', async () => {
  const { probeInventoryModule, probeTaskModule, probeItemContribution } =
    await import('../../../testing/probeManifest')
  const { createElement } = await import('react')
  const second = {
    ...probeTaskModule(),
    key: 'audit',
    order: 5,
    objectContributions: [
      {
        ...probeItemContribution,
        filters: [],
        sorts: undefined,
        mapFilters: undefined,
        MapLayer: undefined,
        invalidates: [['audit', 'findings']],
        Badge: ({ loading }: { loading?: boolean }) =>
          createElement('span', null, loading ? 'audit-loading' : 'audit-badge'),
        PickerLine: undefined,
        ListLine: undefined,
        DetailSection: undefined,
      },
    ],
  }
  return {
    sortManifests: (m: unknown[]) => m,
    moduleManifests: [probeInventoryModule(), second, probeTaskModule()].sort(
      (a, b) => a.order - b.order,
    ),
  }
})

const { default: ListPage } = await import('../list/ListPage')
const { useContributedStates, isLoading } = await import('./useContributedStates')
const { useContributedTargetStates } = await import('./useContributedTargetStates')
const { useContributedFilters } = await import('./useContributedFilters')
const { contributedSortValues, effectiveSort, useContributedSorts, useEffectiveSort } =
  await import('./useContributedSorts')
const { modulesQuery } = await import('../../../api/queries')
const { contributedInvalidations } = await import('../../../modules/objectContributions')
const { useContributedMapFilters } = await import('./useContributedMapFilters')
const { default: ContributedMapLayers } = await import('./ContributedMapLayers')
const { default: ListSortMenu } = await import('../list/ListSortMenu')
const { mapSearchSchemaFor } = await import('../../../modules/map')
const { MapContext } = await import('../../map-gl/MapContext')
const { moduleManifests } = await import('../../../modules/registry')
const { default: ContributedBadges } = await import('./ContributedBadges')
const { default: ContributedDetailSections } = await import('./ContributedDetailSections')
const { default: ContributedPickerLines } = await import('./ContributedPickerLines')
const { default: ContributedListLines } = await import('./ContributedListLines')

const item = { module: 'stock', kind: 'item' }

const activate = (...keys: string[]) =>
  server.use(
    http.get(`${API_BASE}/v1/modules`, () =>
      HttpResponse.json({
        modules: ['stock', ...keys].map((key) => ({
          key,
          kind: key === 'stock' ? 'inventory' : 'task',
        })),
        organizations: [{ organizationId: 'org-1', active: ['stock', ...keys] }],
      }),
    ),
  )

const countStatesRequests = () => {
  const bodies: string[][] = []
  server.use(
    http.post(`${API_BASE}/v1/chore/items/states`, async ({ request }) => {
      const { ids } = (await request.json()) as { ids: string[] }
      bodies.push(ids)
      return HttpResponse.json(Object.fromEntries(ids.map((id) => [id, { status: 'late' }])))
    }),
  )
  return bodies
}

interface Out {
  ids: string[]
  labels: string[]
  params: Record<string, string[]>
}

const readOut = async () => JSON.parse((await screen.findByTestId('out')).textContent ?? '') as Out

const inSuspense = (ui: React.ReactNode) => <Suspense fallback={null}>{ui}</Suspense>

describe('contributed states', () => {
  it('one_states_request_per_active_task_for_the_whole_page', async () => {
    activate('chore')
    const bodies = countStatesRequests()
    const { result } = renderHookWithClient(() => useContributedStates(item, ['a', 'b', 'c']))
    await waitFor(() => expect(result.current.get('chore')).toBeDefined())
    expect(bodies).toEqual([['a', 'b', 'c']])
    expect(result.current.get('chore')?.b).toEqual({ status: 'late' })
  })

  it('two_thousand_ids_make_two_requests', async () => {
    activate('chore')
    const bodies = countStatesRequests()
    const ids = Array.from({ length: 2000 }, (_, index) => `id-${index}`)
    const { result } = renderHookWithClient(() => useContributedStates(item, ids))
    await waitFor(() => expect(Object.keys(result.current.get('chore') ?? {})).toHaveLength(2000))
    expect(bodies.map((body) => body.length)).toEqual([1000, 1000])
    // The batches run in parallel, so they may arrive in either order
    expect(new Set(bodies.flat())).toEqual(new Set(ids))
    expect(result.current.loading?.size).toBe(0)
  })

  it('paging_keeps_the_previous_states_until_the_next_arrive', async () => {
    activate('chore')
    let release: (() => void) | undefined
    server.use(
      http.post(`${API_BASE}/v1/chore/items/states`, async ({ request }) => {
        const { ids } = (await request.json()) as { ids: string[] }
        if (ids[0] === 'b') await new Promise<void>((resolve) => (release = resolve))
        return HttpResponse.json(
          Object.fromEntries(ids.map((id) => [id, { status: id === 'a' ? 'ok' : 'late' }])),
        )
      }),
    )
    let page = ['a']
    const { result, rerender } = renderHookWithClient(() => useContributedStates(item, page))
    await waitFor(() => expect(result.current.get('chore')?.a).toEqual({ status: 'ok' }))

    page = ['b']
    rerender()
    await new Promise((resolve) => setTimeout(resolve, 30))
    expect(result.current.get('chore')?.a).toEqual({ status: 'ok' })
    expect(isLoading(result.current, 'chore', 'a')).toBe(false)
    expect(result.current.get('chore')?.b).toBeUndefined()
    expect(isLoading(result.current, 'chore', 'b')).toBe(true)

    release?.()
    await waitFor(() => expect(result.current.get('chore')?.b).toEqual({ status: 'late' }))
    expect(isLoading(result.current, 'chore', 'b')).toBe(false)
  })

  it('a_failed_request_is_not_loading', async () => {
    activate('chore')
    let calls = 0
    server.use(
      http.post(`${API_BASE}/v1/chore/items/states`, () => {
        calls += 1
        return new HttpResponse(null, { status: 500 })
      }),
    )
    const { result } = renderHookWithClient(() => useContributedStates(item, ['a']))
    await waitFor(() => expect(calls).toBeGreaterThan(0))
    await waitFor(() => expect(result.current.loading?.has('chore')).toBe(false))
    expect(result.current.get('chore')).toBeUndefined()
  })

  it('no_request_without_ids', async () => {
    activate('chore')
    const bodies = countStatesRequests()
    const { result } = renderHookWithClient(() => useContributedStates(item, []))
    await new Promise((resolve) => setTimeout(resolve, 50))
    expect(bodies).toEqual([])
    expect(result.current.size).toBe(0)
  })
})

describe('contributed target states', () => {
  it('one_states_request_for_all_targets_of_a_kind_on_the_page', async () => {
    activate('chore')
    const bodies = countStatesRequests()
    const targets = [
      { module: 'stock', kind: 'item', id: 'a' },
      { module: 'stock', kind: 'item', id: 'b' },
      { module: 'stock', kind: 'other', id: 'x' },
      null,
    ]
    const { result } = renderHookWithClient(() => useContributedTargetStates(targets))
    await waitFor(() => expect(result.current.get('chore')).toBeDefined())
    expect(bodies).toEqual([['a', 'b']])
    expect(result.current.get('chore')?.b).toEqual({ status: 'late' })
  })
})

describe('contributed target states, batched', () => {
  it('two_thousand_targets_make_two_requests', async () => {
    activate('chore')
    const bodies = countStatesRequests()
    const targets = Array.from({ length: 2000 }, (_, index) => ({
      module: 'stock',
      kind: 'item',
      id: `id-${index}`,
    }))
    const { result } = renderHookWithClient(() => useContributedTargetStates(targets))
    await waitFor(() => expect(Object.keys(result.current.get('chore') ?? {})).toHaveLength(2000))
    expect(bodies.map((body) => body.length)).toEqual([1000, 1000])
  })
})

describe('contributed filters', () => {
  const Probe = ({ search }: { search: Record<string, unknown> }) => {
    const { specs, params } = useContributedFilters(item, search, vi.fn())
    return (
      <pre data-testid="out">
        {JSON.stringify({ ids: specs.map((s) => s.id), labels: specs.map((s) => s.label), params })}
      </pre>
    )
  }

  it('filters_carry_the_task_key_in_their_param', async () => {
    activate('chore')
    render(inSuspense(<Probe search={{ 'chore.status': ['late'], other: ['x'] }} />))
    const out = await readOut()
    expect(out.ids).toEqual(['chore.status'])
    expect(out.labels).toEqual(['Status der Aufgabe'])
    expect(out.params).toEqual({ 'chore.status': ['late'] })
  })

  it('a_link_with_a_plain_string_reads_as_unset', async () => {
    activate('chore')
    render(inSuspense(<Probe search={{ 'chore.status': 'late' }} />))
    const out = await readOut()
    expect(out.ids).toEqual(['chore.status'])
    expect(out.params).toEqual({})
  })

  it('an_inactive_task_adds_no_filter_badge_or_section', async () => {
    activate()
    render(
      inSuspense(
        <>
          <Probe search={{ 'chore.status': ['late'] }} />
          <ContributedBadges object={item} states={new Map()} id="a" />
          <ContributedDetailSections object={item} id="a" />
          <ContributedPickerLines object={item} states={new Map()} id="a" />
          <ContributedListLines object={item} states={new Map()} id="a" />
        </>,
      ),
    )
    const out = await readOut()
    expect(out).toEqual({ ids: [], labels: [], params: {} })
    expect(screen.queryByText(/^chore:/)).not.toBeInTheDocument()
    expect(screen.queryByText('audit-badge')).not.toBeInTheDocument()
  })
})

const StatesBadge = () => {
  const states = useContributedStates(item, ['a'])
  return <ContributedBadges object={item} states={states} id="a" />
}

describe('contributed slots', () => {
  it('two_tasks_show_both_badges_in_order', async () => {
    activate('chore', 'audit')
    const states = new Map([['chore', { a: { status: 'late' } }]])
    const { container } = render(
      inSuspense(<ContributedBadges object={item} states={states} id="a" />),
    )
    await screen.findByText('chore:late')
    expect(container.textContent).toBe('chore:lateaudit-badge')
  })

  it('slots_get_loading_while_pending', async () => {
    activate('chore', 'audit')
    let release: (() => void) | undefined
    server.use(
      http.post(`${API_BASE}/v1/chore/items/states`, async () => {
        await new Promise<void>((resolve) => (release = resolve))
        return HttpResponse.json({ a: { status: 'late' } })
      }),
    )
    render(inSuspense(<StatesBadge />))
    expect(await screen.findByText('audit-loading')).toBeInTheDocument()
    expect(screen.getByText('chore:unknown')).toBeInTheDocument()
    await waitFor(() => expect(release).toBeDefined())
    release?.()
    expect(await screen.findByText('chore:late')).toBeInTheDocument()
    expect(screen.getByText('audit-badge')).toBeInTheDocument()
  })

  it('shows_the_unknown_state_for_an_object_without_one', async () => {
    activate('chore')
    render(inSuspense(<ContributedBadges object={item} states={new Map()} id="a" />))
    expect(await screen.findByText('chore:unknown')).toBeInTheDocument()
  })

  it('detail_section_and_picker_line_read_the_object_state', async () => {
    activate('chore')
    countStatesRequests()
    render(
      inSuspense(
        <>
          <ContributedDetailSections object={item} id="a" />
          <ContributedPickerLines
            object={item}
            states={new Map([['chore', { a: { status: 'ok' } }]])}
            id="a"
          />
        </>,
      ),
    )
    expect(await screen.findByText('chore:ok')).toBeInTheDocument()
    expect(await screen.findByText('chore:late')).toBeInTheDocument()
  })

  it('list_line_reads_the_object_state', async () => {
    activate('chore')
    render(
      inSuspense(
        <ContributedListLines
          object={item}
          states={new Map([['chore', { a: { status: 'ok' } }]])}
          id="a"
        />,
      ),
    )
    expect(await screen.findByText('chore-line:ok')).toBeInTheDocument()
  })
})

describe('a probe list page', () => {
  const requests: string[] = []

  const StockList = () => {
    const [search, setSearch] = useState<Record<string, string[] | undefined>>({})
    const [sort, setSort] = useState<{ field: string; order: 'asc' | 'desc' }>()
    const change = (param: string, values: string[]) =>
      setSearch((prev) => ({ ...prev, [param]: values }))
    const { specs, customFilters, params } = useContributedFilters(item, search, change)
    const sortOptions = [{ value: 'name', label: 'Name' }, ...useContributedSorts(item)]
    const query = useQuery({
      queryKey: ['stock', params, sort],
      queryFn: async () => {
        const url = new URL(`${API_BASE}/v1/stock/items`, window.location.origin)
        for (const [key, values] of Object.entries(params))
          for (const value of values) url.searchParams.append(key, value)
        if (sort) {
          url.searchParams.set('sort', sort.field)
          url.searchParams.set('order', sort.order)
        }
        const response = await fetch(url)
        return (await response.json()) as { id: string }[]
      },
    })
    const data = query.data ?? []
    const states = useContributedStates(
      item,
      data.map(({ id }) => id),
    )
    return (
      <ListPage<{ id: string }>
        title="Bestand"
        description="Posten"
        search={{ value: '', onChange: vi.fn(), label: 'Suchen', placeholder: 'Suche' }}
        filters={specs}
        customFilters={customFilters}
        sort={
          <ListSortMenu
            options={sortOptions}
            field={sort?.field ?? 'name'}
            direction={sort?.order ?? 'asc'}
            onChange={(field, order) => setSort({ field, order })}
          />
        }
        onReset={vi.fn()}
        page={{
          data,
          pagination: { currentPage: 1, perPage: 25, totalPages: 1, totalRecords: data.length },
        }}
        isPlaceholderData={false}
        getKey={(row) => row.id}
        renderItem={(row) => (
          <span>
            {row.id} <ContributedBadges object={item} states={states} id={row.id} />
          </span>
        )}
        texts={{
          loading: 'Lädt',
          empty: 'Leer',
          emptyFiltered: 'Nichts passt',
          emptyFilteredAction: 'Zurücksetzen',
          filterNoOptions: 'Keine Optionen',
          resultCount: (count) => `${count} Einträge`,
          resultCountFiltered: (filtered, total) => `${filtered} von ${total} Einträgen`,
        }}
      />
    )
  }

  const answerStock = () =>
    server.use(
      http.get(`${API_BASE}/v1/stock/items`, ({ request }) => {
        requests.push(new URL(request.url).search)
        return HttpResponse.json([{ id: 'i1' }])
      }),
    )

  it('a_probe_list_page_shows_badges_and_sends_the_filter', async () => {
    activate('chore')
    countStatesRequests()
    answerStock()
    const user = userEvent.setup()
    render(inSuspense(<StockList />))
    expect(await screen.findByText('chore:late')).toBeInTheDocument()

    await user.click(screen.getByRole('button', { name: /Status der Aufgabe/ }))
    await user.click(screen.getByRole('option', { name: 'Überfällig' }))

    await waitFor(() => expect(requests[requests.length - 1]).toBe('?chore.status=late'))
  })

  it('a_filter_with_its_own_control_renders_it_and_sends_its_values', async () => {
    activate('chore')
    countStatesRequests()
    answerStock()
    const user = userEvent.setup()
    render(inSuspense(<StockList />))
    expect(await screen.findByText('chore:late')).toBeInTheDocument()
    expect(screen.queryByRole('button', { name: /Trupp/ })).not.toBeInTheDocument()

    const control = screen.getByRole('button', { name: 'chore-crew-filter' })
    expect(control).toHaveAttribute('title', 'Trupp')
    await user.click(control)

    await waitFor(() => expect(requests[requests.length - 1]).toBe('?chore.crew=c-1'))
    expect(screen.getByText('crew-c-1')).toBeInTheDocument()
  })

  it('contributed_sorts_join_the_sort_menu_only_while_the_task_is_active', async () => {
    activate()
    answerStock()
    const user = userEvent.setup()
    const inactive = render(inSuspense(<StockList />))
    await user.click(await screen.findByRole('button', { name: /Name/ }))
    expect(await screen.findByRole('menuitemradio', { name: 'Name' })).toBeInTheDocument()
    expect(screen.queryByRole('menuitemradio', { name: 'Fälligkeit' })).not.toBeInTheDocument()
    inactive.unmount()

    activate('chore')
    countStatesRequests()
    render(inSuspense(<StockList />))
    await screen.findByText('chore:late')
    await user.click(screen.getByRole('button', { name: /Name/ }))
    await user.click(await screen.findByRole('menuitemradio', { name: 'Fälligkeit' }))

    await waitFor(() => expect(requests[requests.length - 1]).toBe('?sort=chore.due&order=asc'))
  })
})

describe('contributed sorts for a loader', () => {
  const withModules = (...active: string[]) => {
    const queryClient = new QueryClient()
    queryClient.setQueryData(modulesQuery().queryKey, {
      modules: ['stock', 'chore', 'audit'].map((key) => ({
        key,
        kind: key === 'stock' ? 'inventory' : 'task',
      })),
      organizations: [{ organizationId: 'org-1', active: ['stock', ...active] }],
    } as never)
    return queryClient
  }

  it('names_the_sorts_of_active_tasks_only', () => {
    expect(contributedSortValues(withModules('chore', 'audit'), item)).toEqual(['chore.due'])
    expect(contributedSortValues(withModules('audit'), item)).toEqual([])
    expect(contributedSortValues(new QueryClient(), item)).toEqual([])
  })

  const own = ['name', 'number']

  it('effective_sort_keeps_a_task_sort_while_the_task_is_active', () => {
    expect(effectiveSort(withModules('chore'), item, own, 'chore.due')).toBe('chore.due')
  })

  it('effective_sort_drops_the_sort_of_an_inactive_task', () => {
    expect(effectiveSort(withModules('audit'), item, own, 'chore.due')).toBeUndefined()
    expect(effectiveSort(new QueryClient(), item, own, 'chore.due')).toBeUndefined()
  })

  it('effective_sort_drops_a_name_the_task_does_not_contribute', () => {
    expect(effectiveSort(withModules('chore'), item, own, 'chore.nope')).toBeUndefined()
    expect(effectiveSort(withModules('chore'), item, own, 'unknown')).toBeUndefined()
  })

  it('effective_sort_keeps_an_own_sort', () => {
    expect(effectiveSort(withModules(), item, own, 'number')).toBe('number')
    expect(effectiveSort(withModules(), item, own, undefined)).toBeUndefined()
  })

  it('an_inventory_change_invalidates_what_the_active_tasks_name', () => {
    expect(contributedInvalidations(withModules('chore', 'audit'), item)).toEqual([
      ['chore', 'crews'],
      ['audit', 'findings'],
    ])
    expect(contributedInvalidations(withModules('audit'), item)).toEqual([['audit', 'findings']])
    expect(contributedInvalidations(withModules(), item)).toEqual([])
    expect(contributedInvalidations(new QueryClient(), item)).toEqual([])
  })
})

describe('effective sort in a component', () => {
  const Probe = ({ raw }: { raw?: string }) => (
    <pre data-testid="sort">{useEffectiveSort(item, ['name', 'number'], raw) ?? 'default'}</pre>
  )

  const sortFor = async (raw?: string) => {
    const view = render(inSuspense(<Probe raw={raw} />))
    const text = (await screen.findByTestId('sort')).textContent
    view.unmount()
    return text
  }

  it('keeps_a_task_sort_while_the_task_is_active', async () => {
    activate('chore')
    expect(await sortFor('chore.due')).toBe('chore.due')
  })

  it('drops_the_sort_of_an_inactive_task', async () => {
    activate()
    expect(await sortFor('chore.due')).toBe('default')
  })

  it('drops_a_name_the_task_does_not_contribute', async () => {
    activate('chore')
    expect(await sortFor('chore.nope')).toBe('default')
  })

  it('keeps_an_own_sort', async () => {
    activate()
    expect(await sortFor('number')).toBe('number')
  })
})

describe('contributed map layers', () => {
  type Listener = () => void

  const fakeMap = (layerIds: string[] = []) => {
    const layers = new Set(layerIds)
    const listeners = new Map<string, Set<Listener>>()
    const map = {
      style: {},
      getLayer: (id: string) => (layers.has(id) ? { id } : undefined),
      on: (event: string, listener: Listener) => {
        listeners.set(event, (listeners.get(event) ?? new Set()).add(listener))
      },
      off: (event: string, listener: Listener) => listeners.get(event)?.delete(listener),
    }
    const addLayer = (id: string) => {
      layers.add(id)
      listeners.get('styledata')?.forEach((listener) => listener())
    }
    const listening = () => [...listeners.values()].reduce((sum, set) => sum + set.size, 0)
    return { map: map as unknown as MaplibreMap, addLayer, listening }
  }

  const StockMap = ({ map = fakeMap(['stock-points']).map }: { map?: MaplibreMap }) => (
    <MapContext value={map}>
      <ContributedMapLayers object={item} bbox="1,2,3,4" ids={['a', 'b']} beforeId="stock-points" />
      <span data-map-layer="stock" />
    </MapContext>
  )

  const layers = (container: HTMLElement) =>
    [...container.querySelectorAll('[data-map-layer]')].map((layer) =>
      layer.getAttribute('data-map-layer'),
    )

  it('map_layers_of_active_tasks_are_drawn_before_the_inventory_lowest_layer', async () => {
    activate('chore', 'audit')
    const { container } = render(inSuspense(<StockMap />))
    expect(
      await screen.findByText('chore-layer:1,2,3,4:a,b:before-stock-points'),
    ).toBeInTheDocument()
    expect(layers(container)).toEqual(['chore', 'stock'])
  })

  it('an_inactive_task_draws_no_layer', async () => {
    activate()
    const { container } = render(inSuspense(<StockMap />))
    await waitFor(() => expect(layers(container)).toEqual(['stock']))
  })

  it('task_layers_wait_until_the_inventory_lowest_layer_is_on_the_map', async () => {
    activate('chore')
    const fake = fakeMap()
    const { container, unmount } = render(inSuspense(<StockMap map={fake.map} />))
    await waitFor(() => expect(layers(container)).toEqual(['stock']))
    await new Promise((resolve) => setTimeout(resolve, 30))
    expect(layers(container)).toEqual(['stock'])
    expect(fake.listening()).toBe(2)

    fake.addLayer('stock-points')
    expect(
      await screen.findByText('chore-layer:1,2,3,4:a,b:before-stock-points'),
    ).toBeInTheDocument()
    expect(layers(container)).toEqual(['chore', 'stock'])
    expect(fake.listening()).toBe(0)
    unmount()
  })

  it('stops_listening_when_unmounted_before_the_layer_appears', async () => {
    activate('chore')
    const fake = fakeMap()
    const { container, unmount } = render(inSuspense(<StockMap map={fake.map} />))
    await waitFor(() => expect(layers(container)).toEqual(['stock']))
    unmount()
    expect(fake.listening()).toBe(0)
  })

  it('without_before_id_task_layers_mount_at_once', async () => {
    activate('chore')
    render(
      inSuspense(
        <MapContext value={fakeMap().map}>
          <ContributedMapLayers object={item} />
        </MapContext>,
      ),
    )
    expect(await screen.findByText('chore-layer:::before-')).toBeInTheDocument()
  })
})

describe('contributed map filters', () => {
  const markerRequests: string[] = []

  const StockMarkers = () => {
    const params = useContributedMapFilters(item)
    const { data } = useQuery({
      queryKey: ['stock', 'markers', params],
      queryFn: async () => {
        const url = new URL(`${API_BASE}/v1/stock/items/markers`, window.location.origin)
        for (const [key, values] of Object.entries(params))
          for (const value of values) url.searchParams.append(key, value)
        const response = await fetch(url)
        return (await response.json()) as { id: string }[]
      },
    })
    return <span>{data ? 'markers' : 'loading'}</span>
  }

  const renderMap = (search: Record<string, unknown>) => {
    const query = Object.entries(search)
      .map(([key, value]) => `${key}=${encodeURIComponent(JSON.stringify(value))}`)
      .join('&')
    const schema = mapSearchSchemaFor(moduleManifests)
    const rootRoute = createRootRoute({
      validateSearch: (raw: Record<string, unknown>) => schema.parse(raw),
      component: () => inSuspense(<StockMarkers />),
    })
    const router = createRouter({
      routeTree: rootRoute,
      history: createMemoryHistory({ initialEntries: [`/?${query}`] }),
    })
    const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } })
    return render(
      <QueryClientProvider client={queryClient}>
        <RouterProvider router={router} />
      </QueryClientProvider>,
    )
  }

  const answerMarkers = () =>
    server.use(
      http.get(`${API_BASE}/v1/stock/items/markers`, ({ request }) => {
        markerRequests.push(new URL(request.url).search)
        return HttpResponse.json([])
      }),
    )

  it('map_filters_in_the_search_reach_the_markers_request', async () => {
    activate('chore')
    answerMarkers()
    renderMap({ 'chore.status': ['late', 'ok'], 'chore.crew': ['c-1'], zoom: 15 })
    expect(await screen.findByText('markers')).toBeInTheDocument()
    expect(markerRequests[markerRequests.length - 1]).toBe('?chore.status=late&chore.status=ok')
  })

  it('an_inactive_task_does_not_steer_the_markers', async () => {
    activate()
    answerMarkers()
    renderMap({ 'chore.status': ['late'] })
    expect(await screen.findByText('markers')).toBeInTheDocument()
    expect(markerRequests[markerRequests.length - 1]).toBe('')
  })
})
