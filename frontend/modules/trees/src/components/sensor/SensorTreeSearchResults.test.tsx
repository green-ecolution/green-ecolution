import { describe, it, expect, vi, beforeEach } from 'vitest'
import { render, screen, fireEvent } from '@testing-library/react'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { Suspense, type ReactNode } from 'react'
import type { TreeResponse, ListResponseTreeResponse } from '@green-ecolution/backend-client'
import { activateModules, answerChoreStates } from '../../testing/probeTask'

vi.mock('../../api/client', async () => {
  const actual = await vi.importActual<typeof import('../../api/client')>('../../api/client')
  return { ...actual, treeApi: { listTrees: vi.fn() } }
})

vi.stubEnv('VITE_AUTH_BYPASS', 'true')

vi.mock('@green-ecolution/module-kit/modules/registry', async () => {
  const { probeTreeTask } = await import('../../testing/probeTask')
  return {
    sortManifests: (manifests: unknown[]) => manifests,
    moduleManifests: [probeTreeTask()],
  }
})

const { default: SensorTreeSearchResults } = await import('./SensorTreeSearchResults')
const { treeApi } = await import('../../api/client')

function makeTree(overrides: Partial<TreeResponse> = {}): TreeResponse {
  return {
    id: 'tree-1',
    species: 'Eiche',
    number: 'T-001',
    latitude: 0,
    longitude: 0,
    createdAt: '2024-01-01T00:00:00Z',
    updatedAt: '2024-01-01T00:00:00Z',
    description: '',
    organizationId: '',
    plantingYear: 2000,
    sensor: null,
    ...overrides,
  }
}

function makeListResponse(
  trees: TreeResponse[],
  totalRecords = trees.length,
): ListResponseTreeResponse {
  return {
    data: trees,
    pagination: {
      totalRecords,
      totalPages: Math.max(1, Math.ceil(totalRecords / 20)),
      currentPage: 1,
      perPage: 20,
    },
  }
}

function renderWithClient(ui: ReactNode) {
  const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } })
  return render(
    <QueryClientProvider client={qc}>
      <Suspense fallback={null}>{ui}</Suspense>
    </QueryClientProvider>,
  )
}

describe('SensorTreeSearchResults', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    activateModules()
  })

  it('shows idle hint when q is empty', async () => {
    renderWithClient(<SensorTreeSearchResults q="" selectedTreeId={null} onSelect={vi.fn()} />)
    expect(await screen.findByText(/Tippe Baumnummer oder Baumart/i)).toBeInTheDocument()
  })

  it('shows idle hint when q is only whitespace', async () => {
    renderWithClient(<SensorTreeSearchResults q="   " selectedTreeId={null} onSelect={vi.fn()} />)
    expect(await screen.findByText(/Tippe Baumnummer oder Baumart/i)).toBeInTheDocument()
  })

  it('shows empty-state when q has no matches', async () => {
    // eslint-disable-next-line @typescript-eslint/unbound-method
    vi.mocked(treeApi.listTrees).mockResolvedValueOnce(makeListResponse([]))

    renderWithClient(<SensorTreeSearchResults q="xyz" selectedTreeId={null} onSelect={vi.fn()} />)

    expect(await screen.findByText(/Keine Bäume gefunden/i)).toBeInTheDocument()
  })

  it('renders rows and calls onSelect for unassigned trees', async () => {
    // eslint-disable-next-line @typescript-eslint/unbound-method
    vi.mocked(treeApi.listTrees).mockResolvedValueOnce(
      makeListResponse([makeTree({ id: 'tree-a', species: 'Eiche', number: 'T-1', sensor: null })]),
    )

    const onSelect = vi.fn()
    renderWithClient(<SensorTreeSearchResults q="T-" selectedTreeId={null} onSelect={onSelect} />)

    const row = await screen.findByRole('button', { name: /Eiche/ })
    fireEvent.click(row)
    expect(onSelect).toHaveBeenCalledWith('tree-a')
  })

  it('shows total count when more results exist than loaded items', async () => {
    // eslint-disable-next-line @typescript-eslint/unbound-method
    vi.mocked(treeApi.listTrees).mockResolvedValueOnce(
      makeListResponse([makeTree({ id: 'tree-a', species: 'Eiche', number: 'T-1' })], 429),
    )

    renderWithClient(<SensorTreeSearchResults q="T-" selectedTreeId={null} onSelect={vi.fn()} />)

    expect(await screen.findByText(/1 von 429 Treffern/)).toBeInTheDocument()
  })

  it('marks rows whose tree has a sensor as not selectable', async () => {
    // eslint-disable-next-line @typescript-eslint/unbound-method
    vi.mocked(treeApi.listTrees).mockResolvedValueOnce(
      makeListResponse([
        makeTree({ id: 'tree-a', species: 'Eiche', number: 'T-1', sensor: null }),
        makeTree({
          id: 'tree-b',
          species: 'Buche',
          number: 'T-2',
          sensor: {
            id: 'eui',
            status: 'online',
            createdAt: '',
            updatedAt: '',
            organizationId: '',
            model: { id: 'model-1', name: 'EcoDrizzler', abilities: [] },
            sensorType: 'lorawan',
            dataHealth: 'ok',
            implausibleRecent: 0,
          },
        }),
      ]),
    )

    const onSelect = vi.fn()
    renderWithClient(<SensorTreeSearchResults q="T-" selectedTreeId={null} onSelect={onSelect} />)

    const buche = await screen.findByRole('button', { name: /Buche/ })
    expect(buche).toHaveAttribute('aria-disabled', 'true')
    expect(buche).toBeDisabled()
    fireEvent.click(buche)
    expect(onSelect).not.toHaveBeenCalled()
    expect(screen.getByText(/Sensor zugeordnet/i)).toBeInTheDocument()
  })

  it('shows the picker line of an active task on each row', async () => {
    activateModules('chore')
    answerChoreStates((ids) => Object.fromEntries(ids.map((id) => [id, { status: 'ok' }])))
    // eslint-disable-next-line @typescript-eslint/unbound-method
    vi.mocked(treeApi.listTrees).mockResolvedValueOnce(
      makeListResponse([
        makeTree({ id: 'tree-a', number: 'T-1' }),
        makeTree({ id: 'tree-b', number: 'T-2' }),
      ]),
    )

    renderWithClient(<SensorTreeSearchResults q="T-" selectedTreeId={null} onSelect={vi.fn()} />)

    expect(await screen.findAllByText('chore:ok')).toHaveLength(2)
  })
})
