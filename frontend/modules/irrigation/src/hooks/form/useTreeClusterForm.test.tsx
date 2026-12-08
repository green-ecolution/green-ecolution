import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest'
import { renderHook, waitFor, act } from '@testing-library/react'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { ReactNode } from 'react'
import { useTreeClusterForm } from './useTreeClusterForm'
import { Toaster } from '@green-ecolution/ui'
import { SoilCondition, WateringStatus } from '@green-ecolution/backend-client'
import useFormDraftStore from '@green-ecolution/module-kit/store/form/formDraftStore'

vi.mock('../../api/client', () => ({
  clusterApi: {
    createCluster: vi.fn(),
    updateCluster: vi.fn(),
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

import { clusterApi } from '../../api/client'
import type { TreeCluster } from '../../api/client'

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
  name: 'Test Cluster',
  address: 'Test Address 123',
  description: '',
  soilCondition: SoilCondition.Ss,
  treeIds: [] as string[],
}

function createMockTreeCluster(overrides: Partial<TreeCluster> = {}): TreeCluster {
  return {
    id: 'cluster-uuid-1',
    name: 'Test Cluster',
    address: 'Test Address 123',
    description: '',
    soilCondition: SoilCondition.Ss,
    wateringStatus: WateringStatus.Good,
    trees: [],
    archived: false,
    region: null,
    latitude: 54.7937,
    longitude: 9.4469,
    createdAt: new Date().toISOString(),
    updatedAt: new Date().toISOString(),
    ...overrides,
  } as TreeCluster
}

describe('useTreeClusterForm', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    useFormDraftStore.getState().clearAllFormDrafts()
  })

  afterEach(() => {
    useFormDraftStore.getState().clearAllFormDrafts()
  })

  it('initializes form with provided default values', () => {
    const { result } = renderHook(
      () => useTreeClusterForm('create', { initForm: defaultInitForm }),
      { wrapper: createWrapper() },
    )

    expect(result.current.form.getValues('name')).toBe('Test Cluster')
    expect(result.current.form.getValues('address')).toBe('Test Address 123')
    expect(result.current.form.getValues('soilCondition')).toBe(SoilCondition.Ss)
    expect(result.current.form.getValues('treeIds')).toEqual([])
  })

  it('returns form methods and mutation state', () => {
    const { result } = renderHook(
      () => useTreeClusterForm('create', { initForm: defaultInitForm }),
      { wrapper: createWrapper() },
    )

    expect(result.current.form).toBeDefined()
    expect(result.current.form.getValues).toBeDefined()
    expect(result.current.form.setValue).toBeDefined()
    expect(result.current.mutate).toBeDefined()
    expect(result.current.isError).toBe(false)
    expect(result.current.error).toBeNull()
  })

  it('calls createTreeCluster API when mutationType is create', async () => {
    const mockResponse = createMockTreeCluster()
    // eslint-disable-next-line @typescript-eslint/unbound-method
    const createMock = vi.mocked(clusterApi.createCluster)
    createMock.mockResolvedValueOnce(mockResponse)

    const { result } = renderHook(
      () => useTreeClusterForm('create', { initForm: defaultInitForm }),
      { wrapper: createWrapper() },
    )

    act(() => {
      result.current.mutate({
        name: 'Test Cluster',
        address: 'Test Address 123',
        description: '',
        soilCondition: SoilCondition.Ss,
        treeIds: [],
      })
    })

    await waitFor(() => {
      expect(createMock).toHaveBeenCalledTimes(1)
      expect(createMock).toHaveBeenCalledWith({
        treeClusterCreateRequest: {
          name: 'Test Cluster',
          address: 'Test Address 123',
          description: '',
          soilCondition: SoilCondition.Ss,
          treeIds: [],
        },
      })
    })
  })

  it('calls updateTreeCluster API when mutationType is update', async () => {
    const mockResponse = createMockTreeCluster({
      id: 'cluster-uuid-5',
      name: 'Updated Cluster',
      address: 'Updated Address',
      soilCondition: SoilCondition.Lu,
    })
    // eslint-disable-next-line @typescript-eslint/unbound-method
    const updateMock = vi.mocked(clusterApi.updateCluster)
    updateMock.mockResolvedValueOnce(mockResponse)

    const updateInitForm = {
      ...defaultInitForm,
      name: 'Updated Cluster',
      address: 'Updated Address',
      soilCondition: SoilCondition.Lu,
    }

    const { result } = renderHook(
      () => useTreeClusterForm('update', { clusterId: '5', initForm: updateInitForm }),
      { wrapper: createWrapper() },
    )

    act(() => {
      result.current.mutate({
        name: 'Updated Cluster',
        address: 'Updated Address',
        description: '',
        soilCondition: SoilCondition.Lu,
        treeIds: [],
      })
    })

    await waitFor(() => {
      expect(updateMock).toHaveBeenCalledTimes(1)
      expect(updateMock).toHaveBeenCalledWith({
        clusterId: '5',
        // eslint-disable-next-line @typescript-eslint/no-unsafe-assignment
        treeClusterUpdateRequest: expect.objectContaining({
          name: 'Updated Cluster',
          address: 'Updated Address',
        }),
      })
    })
  })

  describe('draft management', () => {
    it('clears draft on successful mutation', async () => {
      const mockResponse = createMockTreeCluster()
      // eslint-disable-next-line @typescript-eslint/unbound-method
      const createMock = vi.mocked(clusterApi.createCluster)
      createMock.mockResolvedValueOnce(mockResponse)

      // Pre-populate draft
      useFormDraftStore.getState().setFormDraft('cluster-create', defaultInitForm)

      const { result } = renderHook(
        () => useTreeClusterForm('create', { initForm: defaultInitForm }),
        { wrapper: createWrapper() },
      )

      // Verify draft exists before mutation
      expect(useFormDraftStore.getState().formDrafts['cluster-create']).toBeDefined()

      act(() => {
        result.current.mutate({
          name: 'Test Cluster',
          address: 'Test Address 123',
          description: '',
          soilCondition: SoilCondition.Ss,
          treeIds: [],
        })
      })

      await waitFor(() => {
        expect(useFormDraftStore.getState().formDrafts['cluster-create']).toBeUndefined()
      })
    })

    it('returns navigationBlocker with correct message', () => {
      const { result } = renderHook(
        () => useTreeClusterForm('create', { initForm: defaultInitForm }),
        { wrapper: createWrapper() },
      )

      expect(result.current.navigationBlocker).toBeDefined()
      expect(result.current.navigationBlocker.message).toContain('Bewässerungsgruppe')
    })
  })

  it('a_saved_group_refreshes_the_states_and_sensors_of_its_trees', async () => {
    const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } })
    const statesKey = ['irrigation-trees', 'states', 'ids', ['t1']]
    const sensorsKey = ['sensors', 'of-cluster', 'cluster-uuid-1']
    queryClient.setQueryData(statesKey, { t1: { wateringStatus: WateringStatus.Good } })
    queryClient.setQueryData(sensorsKey, [])
    // eslint-disable-next-line @typescript-eslint/unbound-method
    vi.mocked(clusterApi.updateCluster).mockResolvedValueOnce(createMockTreeCluster())

    const { result } = renderHook(
      () =>
        useTreeClusterForm('update', { clusterId: 'cluster-uuid-1', initForm: defaultInitForm }),
      {
        wrapper: ({ children }: { children: ReactNode }) => (
          <QueryClientProvider client={queryClient}>{children}</QueryClientProvider>
        ),
      },
    )
    act(() => {
      result.current.mutate({ ...defaultInitForm, treeIds: ['t1'] })
    })

    await waitFor(() => {
      expect(queryClient.getQueryState(statesKey)?.isInvalidated).toBe(true)
      expect(queryClient.getQueryState(sensorsKey)?.isInvalidated).toBe(true)
    })
  })
})
