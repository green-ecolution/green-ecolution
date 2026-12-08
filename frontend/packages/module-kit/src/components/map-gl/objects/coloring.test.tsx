import { Suspense } from 'react'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { http, HttpResponse } from 'msw'
import { act } from 'react'
import { render, renderHookWithClient, screen, userEvent, waitFor } from '../../../testing/utils'
import { server } from '../../../testing/mocks/server'
import { API_BASE } from '../../../testing/api'
import type { MapColoring } from '../coloring'

vi.stubEnv('VITE_AUTH_BYPASS', 'true')

vi.mock('../../../modules/registry', async () => {
  const { probeInventoryModule, probeTaskModule, probeItemContribution, probeKey } =
    await import('../../../testing/probeManifest')
  const audit = {
    ...probeTaskModule(),
    key: 'audit',
    order: 5,
    objectContributions: [
      {
        ...probeItemContribution,
        coloring: {
          ...probeItemContribution.coloring,
          labelKey: probeKey('chore.filter.status'),
          toValue: () => 'ok',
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

const ready = (result: { current: { choices: unknown[] } }, count: number) =>
  waitFor(() => expect(result.current.choices).toHaveLength(count))

beforeEach(() => {
  useMapViewStore.setState({ coloringChoices: {} })
})

describe('contributed map coloring', () => {
  it('one_bbox_request_for_the_chosen_task', async () => {
    activate('chore', 'audit')
    const requests = trackBboxRequests()
    const { result } = renderHookWithClient(() => useContributedColoring(item, bbox, fallback))
    await ready(result, 2)
    await waitFor(() => expect(requests).toEqual([bbox]))
    expect(result.current.choice).toBe('chore')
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
    const points = [{ id: 'a', latitude: 0, longitude: 0 }]
    expect(result.current.decorate(points)).toBe(points)
    expect(result.current.legend).toBeUndefined()
    expect(result.current.choices).toEqual([])
    expect(requests).toEqual([])
  })
})
