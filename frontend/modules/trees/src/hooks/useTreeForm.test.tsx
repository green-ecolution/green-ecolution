import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest'
import { renderHook, waitFor, act } from '@testing-library/react'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { ReactNode } from 'react'
import { useTreeForm } from './useTreeForm'
import { Toaster } from '@green-ecolution/ui'
import useFormDraftStore from '@green-ecolution/module-kit/store/form/formDraftStore'

vi.mock('../api/client', () => ({
  treeApi: {
    createTree: vi.fn(),
    updateTree: vi.fn(),
  },
}))

const mockUseBlocker = vi.fn().mockReturnValue({
  proceed: vi.fn(),
  reset: vi.fn(),
  status: 'idle',
})

vi.mock('@tanstack/react-router', () => ({
  useNavigate: () => vi.fn().mockResolvedValue(undefined),
  useRouter: () => ({ invalidate: vi.fn().mockResolvedValue(undefined) }),
  // eslint-disable-next-line @typescript-eslint/no-unsafe-return
  useBlocker: (...args: unknown[]) => mockUseBlocker(...args),
}))

vi.mock('@green-ecolution/module-kit/modules/registry', async () => {
  const { probeTreeTask } = await import('../testing/probeTask')
  const { treesManifest } = await import('../manifest')
  return {
    sortManifests: (manifests: unknown[]) => manifests,
    moduleManifests: [treesManifest, probeTreeTask()],
  }
})

import { treeApi } from '../api/client'
import type { Tree } from '../api/client'
import { modulesQuery } from '@green-ecolution/module-kit/api/queries'

function createWrapper() {
  const queryClient = new QueryClient({
    defaultOptions: {
      queries: { retry: false },
      mutations: { retry: false, throwOnError: false },
    },
  })

  return ({ children }: { children: ReactNode }) => (
    <QueryClientProvider client={queryClient}>
      {children}
      <Toaster />
    </QueryClientProvider>
  )
}

const defaultInitForm = {
  latitude: 53.5511,
  longitude: 9.9937,
  number: 'T-001',
  species: 'Oak',
  plantingYear: 2023,
  description: '',
}

describe('useTreeForm', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    useFormDraftStore.getState().clearAllFormDrafts()
  })

  afterEach(() => {
    useFormDraftStore.getState().clearAllFormDrafts()
  })

  it('initializes form with provided default values', () => {
    const { result } = renderHook(() => useTreeForm('create', { initForm: defaultInitForm }), {
      wrapper: createWrapper(),
    })

    expect(result.current.form.getValues('number')).toBe('T-001')
    expect(result.current.form.getValues('species')).toBe('Oak')
    expect(result.current.form.getValues('latitude')).toBe(53.5511)
    expect(result.current.form.getValues('longitude')).toBe(9.9937)
  })

  it('returns form methods', () => {
    const { result } = renderHook(() => useTreeForm('create', { initForm: defaultInitForm }), {
      wrapper: createWrapper(),
    })

    expect(result.current.form).toBeDefined()
    expect(result.current.mutate).toBeDefined()
    expect(result.current.isError).toBe(false)
    expect(result.current.error).toBeNull()
  })

  it('calls createTree API when mutationType is create', async () => {
    const mockResponse = {
      id: 'tree-uuid-1',
      number: 'T-001',
      species: 'Oak',
      latitude: 53.5511,
      longitude: 9.9937,
      plantingYear: 2023,
    } as unknown as Tree
    // eslint-disable-next-line @typescript-eslint/unbound-method
    const createTreeMock = vi.mocked(treeApi.createTree)
    createTreeMock.mockResolvedValueOnce(mockResponse)

    const { result } = renderHook(() => useTreeForm('create', { initForm: defaultInitForm }), {
      wrapper: createWrapper(),
    })

    act(() => {
      result.current.mutate({
        latitude: 53.5511,
        longitude: 9.9937,
        number: 'T-001',
        species: 'Oak',
        plantingYear: 2023,
        description: '',
      })
    })

    await waitFor(() => {
      expect(createTreeMock).toHaveBeenCalledWith({
        treeCreateRequest: {
          latitude: 53.5511,
          longitude: 9.9937,
          number: 'T-001',
          species: 'Oak',
          plantingYear: 2023,
          description: '',
        },
      })
    })
  })

  it('calls updateTree API when mutationType is update', async () => {
    const mockResponse = {
      id: 'tree-uuid-5',
      number: 'T-005',
      species: 'Maple',
      latitude: 53.5511,
      longitude: 9.9937,
      plantingYear: 2022,
    } as unknown as Tree
    // eslint-disable-next-line @typescript-eslint/unbound-method
    const updateTreeMock = vi.mocked(treeApi.updateTree)
    updateTreeMock.mockResolvedValueOnce(mockResponse)

    const updateInitForm = {
      ...defaultInitForm,
      number: 'T-005',
      species: 'Maple',
      plantingYear: 2022,
    }

    const { result } = renderHook(
      () => useTreeForm('update', { treeId: '5', initForm: updateInitForm }),
      { wrapper: createWrapper() },
    )

    act(() => {
      result.current.mutate({
        latitude: 53.5511,
        longitude: 9.9937,
        number: 'T-005',
        species: 'Maple',
        plantingYear: 2022,
        description: '',
      })
    })

    await waitFor(() => {
      expect(updateTreeMock).toHaveBeenCalledWith(
        expect.objectContaining({
          treeId: '5',
          treeUpdateRequest: expect.objectContaining({ species: 'Maple' }) as unknown,
        }),
      )
    })
  })

  it('words a validation issue from the trees catalog', async () => {
    const { result } = renderHook(
      () => useTreeForm('create', { initForm: { ...defaultInitForm, species: '' } }),
      { wrapper: createWrapper() },
    )

    await act(() => result.current.form.trigger('species'))

    expect(result.current.form.getFieldState('species').error?.message).toBe(
      'Art ist erforderlich.',
    )
  })

  describe('draft management', () => {
    it('clears draft on successful mutation', async () => {
      const mockResponse = {
        id: 'tree-uuid-1',
        number: 'T-001',
        species: 'Oak',
        latitude: 53.5511,
        longitude: 9.9937,
        plantingYear: 2023,
      } as unknown as Tree
      // eslint-disable-next-line @typescript-eslint/unbound-method
      const createTreeMock = vi.mocked(treeApi.createTree)
      createTreeMock.mockResolvedValueOnce(mockResponse)

      // Pre-populate draft
      useFormDraftStore.getState().setFormDraft('tree-create', defaultInitForm)

      const { result } = renderHook(() => useTreeForm('create', { initForm: defaultInitForm }), {
        wrapper: createWrapper(),
      })

      // Verify draft exists before mutation
      expect(useFormDraftStore.getState().formDrafts['tree-create']).toBeDefined()

      act(() => {
        result.current.mutate({
          latitude: 53.5511,
          longitude: 9.9937,
          number: 'T-001',
          species: 'Oak',
          plantingYear: 2023,
          description: '',
        })
      })

      await waitFor(() => {
        expect(useFormDraftStore.getState().formDrafts['tree-create']).toBeUndefined()
      })
    })

    it('returns navigationBlocker with correct message', () => {
      const { result } = renderHook(() => useTreeForm('create', { initForm: defaultInitForm }), {
        wrapper: createWrapper(),
      })

      expect(result.current.navigationBlocker).toBeDefined()
      expect(result.current.navigationBlocker.message).toContain('Baum')
    })
  })

  it('a_save_refreshes_what_an_active_task_keeps_about_the_trees', async () => {
    const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } })
    queryClient.setQueryData(modulesQuery().queryKey, {
      modules: [
        { key: 'trees', kind: 'inventory' },
        { key: 'chore', kind: 'task' },
      ],
      organizations: [{ organizationId: 'org-1', active: ['trees', 'chore'] }],
    } as never)
    queryClient.setQueryData(['chore', 'crews'], ['c-1'])
    // eslint-disable-next-line @typescript-eslint/unbound-method
    vi.mocked(treeApi.createTree).mockResolvedValueOnce({ id: 'tree-uuid-1' } as unknown as Tree)

    const { result } = renderHook(() => useTreeForm('create', { initForm: defaultInitForm }), {
      wrapper: ({ children }: { children: ReactNode }) => (
        <QueryClientProvider client={queryClient}>{children}</QueryClientProvider>
      ),
    })
    act(() => {
      result.current.mutate({ ...defaultInitForm })
    })

    await waitFor(() =>
      expect(queryClient.getQueryState(['chore', 'crews'])?.isInvalidated).toBe(true),
    )
  })
})
