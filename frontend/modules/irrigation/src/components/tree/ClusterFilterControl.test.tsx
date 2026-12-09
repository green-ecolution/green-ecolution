import { beforeEach, describe, expect, it, vi } from 'vitest'
import { fireEvent, render, screen } from '@testing-library/react'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import type { ReactElement } from 'react'

vi.mock('../../api/queries', async () => {
  const actual = await vi.importActual<typeof import('../../api/queries')>('../../api/queries')
  return {
    ...actual,
    clusterQueries: {
      ...actual.clusterQueries,
      list: () => ({
        queryKey: ['cluster-filter-control-test'],
        queryFn: () =>
          Promise.resolve({
            data: [
              { id: 'cluster-1', name: 'Bahnhofstraße Nord' },
              { id: 'cluster-2', name: 'Hafenspitze' },
            ],
          }),
      }),
      detail: (id: string) => ({
        queryKey: ['cluster-filter-control-test', id],
        queryFn: () => Promise.resolve({ id, name: `Gruppe ${id}` }),
      }),
    },
  }
})

const { ClusterFilterChips, ClusterFilterControl } = await import('./ClusterFilterControl')

const renderWithClient = (ui: ReactElement) =>
  render(
    <QueryClientProvider
      client={new QueryClient({ defaultOptions: { queries: { retry: false } } })}
    >
      {ui}
    </QueryClientProvider>,
  )

describe('ClusterFilterControl', () => {
  const onChange = vi.fn()
  beforeEach(() => onChange.mockReset())

  it('the_cluster_filter_loads_its_options', async () => {
    renderWithClient(<ClusterFilterControl label="Gruppe" value={[]} onChange={onChange} />)

    fireEvent.click(screen.getByRole('button', { name: /^Gruppe/ }))

    expect(await screen.findByRole('option', { name: 'Bahnhofstraße Nord' })).toBeInTheDocument()
    expect(screen.getByRole('option', { name: 'Hafenspitze' })).toBeInTheDocument()
    expect(screen.getByRole('option', { name: 'Mit Gruppe' })).toBeInTheDocument()
    expect(screen.getByRole('option', { name: 'Ohne Gruppe' })).toBeInTheDocument()
  })

  it('picking a group narrows to it and drops any or none', async () => {
    renderWithClient(<ClusterFilterControl label="Gruppe" value={['any']} onChange={onChange} />)

    fireEvent.click(screen.getByRole('button', { name: /^Gruppe/ }))
    fireEvent.click(await screen.findByRole('option', { name: 'Hafenspitze' }))

    expect(onChange).toHaveBeenCalledExactlyOnceWith(['cluster-2'])
  })

  it('picking without group replaces the picked groups', async () => {
    renderWithClient(
      <ClusterFilterControl label="Gruppe" value={['cluster-1']} onChange={onChange} />,
    )

    fireEvent.click(screen.getByRole('button', { name: /^Gruppe/ }))
    fireEvent.click(await screen.findByRole('option', { name: 'Ohne Gruppe' }))

    expect(onChange).toHaveBeenCalledExactlyOnceWith(['none'])
  })

  it('names a chosen group beyond the first page and the any and none choices', async () => {
    renderWithClient(
      <ClusterFilterChips value={['any', 'cluster-9', 'none']} onChange={onChange} />,
    )

    expect(await screen.findByText('Gruppe cluster-9')).toBeInTheDocument()
    expect(screen.getByText('Mit Gruppe')).toBeInTheDocument()
    expect(screen.getByText('Ohne Gruppe')).toBeInTheDocument()
  })
})
