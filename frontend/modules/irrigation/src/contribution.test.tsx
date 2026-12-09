import { beforeEach, describe, expect, it, vi } from 'vitest'
import { render, renderHook, screen, waitFor } from '@testing-library/react'
import { http, HttpResponse } from 'msw'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { Suspense, type ReactNode } from 'react'
import ContributedBadges from '@green-ecolution/module-kit/components/general/objects/ContributedBadges'
import { useContributedStates } from '@green-ecolution/module-kit/components/general/objects/useContributedStates'
import { useContributedColoring } from '@green-ecolution/module-kit/components/map-gl/objects/useContributedColoring'
import type { MapColoring } from '@green-ecolution/module-kit/components/map-gl/coloring'
import { server } from '@green-ecolution/module-kit/testing/mocks/server'
import { API_BASE } from '@green-ecolution/module-kit/testing/api'
import { treeObject } from './lib/targets'
import { wateringStatusColoring } from './lib/mapStyle'

vi.stubEnv('VITE_AUTH_BYPASS', 'true')

const neutral: MapColoring = { property: 'neutral', fallback: '#A2A2A2', groups: [] }

const activate = (...keys: string[]) =>
  server.use(
    http.get(`${API_BASE}/v1/modules`, () =>
      HttpResponse.json({
        modules: keys.map((key) => ({ key, kind: key === 'trees' ? 'inventory' : 'task' })),
        organizations: [{ organizationId: 'org-1', active: keys }],
      }),
    ),
  )

const answerStates = () =>
  server.use(
    http.post(`${API_BASE}/v1/irrigation/trees/states`, () =>
      HttpResponse.json({ t1: { watering_status: 'bad', cluster_id: null } }),
    ),
  )

const makeWrapper = () => {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } })
  return ({ children }: { children: ReactNode }) => (
    <QueryClientProvider client={client}>
      <Suspense fallback={null}>{children}</Suspense>
    </QueryClientProvider>
  )
}

const TreeBadges = () => {
  const states = useContributedStates(treeObject, ['t1'])
  return (
    <div>
      <span>tree</span>
      <ContributedBadges object={treeObject} states={states} id="t1" />
    </div>
  )
}

describe('irrigation on the trees', () => {
  beforeEach(() => answerStates())

  it('badges a tree with its watering status', async () => {
    activate('trees', 'irrigation')
    render(<TreeBadges />, { wrapper: makeWrapper() })

    expect(await screen.findByText('Sehr trocken')).toBeInTheDocument()
  })

  it('colors the tree map by watering status', async () => {
    activate('trees', 'irrigation')
    const { result } = renderHook(() => useContributedColoring(treeObject, undefined, neutral), {
      wrapper: makeWrapper(),
    })

    await waitFor(() => expect(result.current.coloring).toBe(wateringStatusColoring))
  })

  describe('a tenant with trees only', () => {
    beforeEach(() => activate('trees'))

    it('shows no watering status on the tree', async () => {
      render(<TreeBadges />, { wrapper: makeWrapper() })

      await screen.findByText('tree')
      await new Promise((resolve) => setTimeout(resolve, 200))
      expect(screen.queryByText('Sehr trocken')).not.toBeInTheDocument()
    })

    it('keeps the tree map neutral and offers no watering coloring', async () => {
      const { result } = renderHook(() => useContributedColoring(treeObject, undefined, neutral), {
        wrapper: makeWrapper(),
      })

      await waitFor(() => expect(result.current.choices).toEqual([]))
      expect(result.current.coloring).toBe(neutral)
    })
  })
})
