import { Suspense } from 'react'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { http, HttpResponse } from 'msw'
import { act } from 'react'
import { render, renderHookWithClient, screen, userEvent, waitFor } from '../../../testing/utils'
import { server } from '../../../testing/mocks/server'
import { API_BASE } from '../../../testing/api'
import type { MapColoring } from '../coloring'
import type { MapPoint } from '../layers/usePointLayer'

vi.stubEnv('VITE_AUTH_BYPASS', 'true')

vi.mock('../../../modules/registry', async () => {
  const { probeInventoryModule, probeTaskModule, probeItemContribution, probeKey } =
    await import('../../../testing/probeManifest')
  const { API_BASE } = await import('../../../testing/api')
  const audit = {
    ...probeTaskModule(),
    key: 'audit',
    order: 5,
    objectContributions: [
      {
        ...probeItemContribution,
        statesInBbox: (box: string) => ({
          queryKey: ['audit', 'item-states', 'bbox', box],
          queryFn: async () => {
            const response = await fetch(`${API_BASE}/v1/audit/items/states?bbox=${box}`)
            return (await response.json()) as Record<string, unknown>
          },
        }),
        coloring: {
          ...probeItemContribution.coloring,
          labelKey: probeKey('chore.filter.status'),
          toValue: (state?: unknown) => (state ? 'seen' : 'none'),
        },
      },
    ],
  }
  return {
    sortManifests: (m: unknown[]) => m,
    moduleManifests: [probeInventoryModule(), audit, probeTaskModule()].sort(
      (a, b) => a.order - b.order,
    ),
  }
})

const { default: useMapViewStore } = await import('../../../store/mapViewStore')
const { useContributedColoring } = await import('./useContributedColoring')
const { default: ColoringChoice } = await import('./ColoringChoice')

const item = { module: 'stock', kind: 'item' }
const fallback: MapColoring = { property: 'own', fallback: '#000000', groups: [] }
const bbox = '1,2,3,4'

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

const trackBboxRequests = () => {
  const requests: string[] = []
  server.use(
    http.get(`${API_BASE}/v1/chore/items/states`, ({ request }) => {
      requests.push(new URL(request.url).searchParams.get('bbox') ?? '')
      return HttpResponse.json({ a: { status: 'late' } })
    }),
  )
  return requests
}

const trackAuditRequests = () => {
  const requests: string[] = []
  server.use(
    http.get(`${API_BASE}/v1/audit/items/states`, ({ request }) => {
      requests.push(new URL(request.url).searchParams.get('bbox') ?? '')
      return HttpResponse.json({})
    }),
  )
  return requests
}

const ready = (result: { current: { choices: unknown[] } }, count: number) =>
  waitFor(() => expect(result.current.choices).toHaveLength(count))

beforeEach(() => {
  useMapViewStore.setState({ coloringChoices: {} })
})

describe('contributed map coloring', () => {
  it('one_bbox_request_for_the_chosen_task', async () => {
    activate('chore', 'audit')
    const requests = trackBboxRequests()
    const auditRequests = trackAuditRequests()
    const { result } = renderHookWithClient(() => useContributedColoring(item, bbox, fallback))
    await ready(result, 2)
    await waitFor(() => expect(requests).toEqual([bbox]))
    expect(result.current.choice).toBe('chore')
    expect(auditRequests).toEqual([])
    act(() => result.current.choose('audit'))
    await waitFor(() => expect(auditRequests).toEqual([bbox]))
    expect(requests).toEqual([bbox])
  })

  it('points_get_the_contributed_property', async () => {
    activate('chore')
    trackBboxRequests()
    const { result } = renderHookWithClient(() => useContributedColoring(item, bbox, fallback))
    await ready(result, 1)
    await waitFor(() => {
      const [a, b] = result.current.decorate([
        { id: 'a', latitude: 0, longitude: 0 },
        { id: 'b', latitude: 0, longitude: 0 },
      ])
      expect(a?.properties).toEqual({ choreStatus: 'late' })
      expect(b?.properties).toEqual({ choreStatus: 'unknown' })
    })
    expect(result.current.coloring.property).toBe('choreStatus')
  })

  it('a_pan_keeps_the_states_but_a_task_switch_drops_them', async () => {
    activate('chore', 'audit')
    let release: () => void = vi.fn()
    const gate = new Promise<void>((resolve) => {
      release = resolve
    })
    server.use(
      http.get(`${API_BASE}/v1/chore/items/states`, async ({ request }) => {
        if (new URL(request.url).searchParams.get('bbox') === 'pan') await gate
        return HttpResponse.json({ a: { status: 'late' } })
      }),
      http.get(`${API_BASE}/v1/audit/items/states`, () => HttpResponse.json({})),
    )
    let box = bbox
    const points: MapPoint[] = [{ id: 'a', latitude: 0, longitude: 0 }]
    const statusOf = (current: { decorate: (p: MapPoint[]) => MapPoint[] }) =>
      current.decorate(points)[0]?.properties?.choreStatus
    const { result, rerender } = renderHookWithClient(() =>
      useContributedColoring(item, box, fallback),
    )
    await waitFor(() => expect(statusOf(result.current)).toBe('late'))

    box = 'pan'
    rerender()
    expect(statusOf(result.current)).toBe('late')
    release()

    act(() => result.current.choose('audit'))
    await waitFor(() => expect(result.current.choice).toBe('audit'))
    expect(statusOf(result.current)).toBe('none')
  })

  it('invalidating_the_task_prefix_refetches_the_bbox_states', async () => {
    activate('chore')
    const requests = trackBboxRequests()
    const { result, queryClient } = renderHookWithClient(() =>
      useContributedColoring(item, bbox, fallback),
    )
    await waitFor(() => expect(requests).toEqual([bbox]))
    await act(() => queryClient.invalidateQueries({ queryKey: ['chore'] }))
    await waitFor(() => expect(requests).toEqual([bbox, bbox]))
    expect(result.current.choice).toBe('chore')
  })

  it('the_legend_follows_the_choice', async () => {
    activate('chore', 'audit')
    trackBboxRequests()
    const { result } = renderHookWithClient(() => useContributedColoring(item, bbox, fallback))
    await ready(result, 2)
    expect(result.current.legend?.heading).toBe('Aufgabenstatus')
    act(() => result.current.choose('audit'))
    await waitFor(() => expect(result.current.legend?.heading).toBe('Status der Aufgabe'))
    expect(result.current.legend?.groups[0]?.map(({ label }) => label)).toEqual([
      'In Ordnung',
      'Überfällig',
      'Unbekannt',
    ])
  })

  it('a_stored_choice_that_is_gone_falls_back_to_the_first', async () => {
    useMapViewStore.setState({ coloringChoices: { 'stock.item': 'gone' } })
    activate('chore', 'audit')
    trackBboxRequests()
    const { result } = renderHookWithClient(() => useContributedColoring(item, bbox, fallback))
    await ready(result, 2)
    expect(result.current.choice).toBe('chore')
  })

  it('the_choice_is_hidden_with_one_task', async () => {
    activate('chore')
    trackBboxRequests()
    const { result } = renderHookWithClient(() => useContributedColoring(item, bbox, fallback))
    await ready(result, 1)
    const { container } = render(
      <ColoringChoice
        choices={result.current.choices}
        choice={result.current.choice}
        onChoose={result.current.choose}
      />,
    )
    expect(container.querySelector('label')).toBeNull()
  })

  it('the_choice_lists_both_tasks_and_chooses', async () => {
    activate('chore', 'audit')
    trackBboxRequests()
    const onChoose = vi.fn()
    const { result } = renderHookWithClient(() => useContributedColoring(item, bbox, fallback))
    await ready(result, 2)
    render(
      <Suspense fallback={null}>
        <ColoringChoice
          choices={result.current.choices}
          choice={result.current.choice}
          onChoose={onChoose}
        />
      </Suspense>,
    )
    await userEvent.selectOptions(screen.getByRole('combobox'), 'audit')
    expect(onChoose).toHaveBeenCalledWith('audit')
  })

  it('without_tasks_the_fallback_coloring_applies', async () => {
    activate()
    const requests = trackBboxRequests()
    const { result } = renderHookWithClient(() => useContributedColoring(item, bbox, fallback))
    await waitFor(() => expect(result.current.coloring).toBe(fallback))
    const points: MapPoint[] = [{ id: 'a', latitude: 0, longitude: 0 }]
    expect(result.current.decorate(points)).toBe(points)
    expect(result.current.legend).toBeUndefined()
    expect(result.current.choices).toEqual([])
    expect(requests).toEqual([])
  })
})
