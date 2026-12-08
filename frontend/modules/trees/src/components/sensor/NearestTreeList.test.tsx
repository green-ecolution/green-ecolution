import { describe, it, expect, vi, beforeEach } from 'vitest'
import { render, screen, fireEvent } from '@testing-library/react'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { Suspense, type ReactNode } from 'react'
import type { TreeWithDistance } from '../../api/client'
import { activateModules, answerChoreStates } from '../../testing/probeTask'

vi.stubEnv('VITE_AUTH_BYPASS', 'true')

vi.mock('@green-ecolution/module-kit/modules/registry', async () => {
  const { probeTreeTask } = await import('../../testing/probeTask')
  return {
    sortManifests: (manifests: unknown[]) => manifests,
    moduleManifests: [probeTreeTask()],
  }
})

const { default: NearestTreeList } = await import('./NearestTreeList')

function makeEntry(
  overrides: { id?: string; species?: string; number?: string; sensor?: unknown } = {},
): TreeWithDistance {
  return {
    tree: {
      id: overrides.id ?? 'tree-1',
      species: overrides.species ?? 'Eiche',
      number: overrides.number ?? 'T-001',
      latitude: 0,
      longitude: 0,
      sensor: overrides.sensor,
    } as TreeWithDistance['tree'],
    distanceMeters: 12,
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

describe('NearestTreeList', () => {
  beforeEach(() => {
    activateModules()
  })

  it('disables items whose tree already has a sensor', async () => {
    const entry = makeEntry({ id: 'tree-2', sensor: { id: 'eui-x' } })
    const onSelect = vi.fn()
    renderWithClient(<NearestTreeList trees={[entry]} selectedTreeId={null} onSelect={onSelect} />)

    const item = await screen.findByRole('button', { name: /Eiche/ })
    expect(item).toHaveAttribute('aria-disabled', 'true')
    expect(item).toBeDisabled()
    expect(screen.getByText(/Sensor zugeordnet/i)).toBeInTheDocument()

    fireEvent.click(item)
    expect(onSelect).not.toHaveBeenCalled()
  })

  it('auto-selects the first non-assigned tree on mount', async () => {
    const onSelect = vi.fn()
    const entries = [
      makeEntry({ id: 'tree-a', sensor: { id: 'eui-x' } }),
      makeEntry({ id: 'tree-b' }),
    ]
    renderWithClient(<NearestTreeList trees={entries} selectedTreeId={null} onSelect={onSelect} />)

    await screen.findAllByRole('button')
    expect(onSelect).toHaveBeenCalledWith('tree-b')
    expect(onSelect).not.toHaveBeenCalledWith('tree-a')
  })

  it('does not auto-select when every tree is assigned', async () => {
    const onSelect = vi.fn()
    const entries = [
      makeEntry({ id: 'tree-a', sensor: { id: 'eui-x' } }),
      makeEntry({ id: 'tree-b', sensor: { id: 'eui-y' } }),
    ]
    renderWithClient(<NearestTreeList trees={entries} selectedTreeId={null} onSelect={onSelect} />)

    await screen.findAllByRole('button')
    expect(onSelect).not.toHaveBeenCalled()
  })

  it('allows selecting an unassigned item', async () => {
    const onSelect = vi.fn()
    const entries = [makeEntry({ id: 'tree-a' })]
    renderWithClient(<NearestTreeList trees={entries} selectedTreeId={null} onSelect={onSelect} />)

    const item = await screen.findByRole('button', { name: /Eiche/ })
    expect(item).not.toBeDisabled()
    fireEvent.click(item)
    expect(onSelect).toHaveBeenCalledWith('tree-a')
  })

  it('shows no task line without an active task', async () => {
    renderWithClient(
      <NearestTreeList trees={[makeEntry()]} selectedTreeId="tree-1" onSelect={vi.fn()} />,
    )

    await screen.findByRole('button', { name: /Eiche/ })
    expect(screen.queryByText(/^chore:/)).not.toBeInTheDocument()
  })

  it('shows the picker line of an active task', async () => {
    activateModules('chore')
    const requests = answerChoreStates((ids) =>
      Object.fromEntries(ids.map((id) => [id, { status: 'late' }])),
    )
    renderWithClient(
      <NearestTreeList trees={[makeEntry()]} selectedTreeId="tree-1" onSelect={vi.fn()} />,
    )

    expect(await screen.findByText('chore:late')).toBeInTheDocument()
    expect(requests).toEqual([['tree-1']])
  })
})
