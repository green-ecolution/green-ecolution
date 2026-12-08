import { describe, it, expect, vi, beforeEach } from 'vitest'
import type { ListResponseTreeClusterInListResponse } from '@green-ecolution/backend-client'
import { clusterQueries } from './queries'
import type { TreeCluster } from './client'

vi.mock('./client', () => ({
  clusterApi: {
    listClusters: vi.fn(),
    getCluster: vi.fn(),
  },
}))

import { clusterApi } from './client'

describe('Irrigation Query Functions', () => {
  beforeEach(() => {
    vi.clearAllMocks()
  })

  describe('TreeCluster Queries', () => {
    describe('clusterQueries.list', () => {
      it('returns correct query options for fetching all clusters', () => {
        const options = clusterQueries.list()

        expect(options.queryKey).toContain('treeclusters')
        expect(options.queryFn).toBeDefined()
      })

      it('calls clusterApi.listClusters when queryFn is executed', async () => {
        const mockResponse = { data: [] } as unknown as ListResponseTreeClusterInListResponse
        // eslint-disable-next-line @typescript-eslint/unbound-method
        vi.mocked(clusterApi.listClusters).mockResolvedValueOnce(mockResponse)

        const options = clusterQueries.list()
        const result = await options.queryFn!({} as never)

        // eslint-disable-next-line @typescript-eslint/unbound-method
        expect(clusterApi.listClusters).toHaveBeenCalledWith(undefined)
        expect(result).toEqual(mockResponse)
      })
    })

    describe('clusterQueries.detail', () => {
      it('returns correct query options for fetching single cluster', () => {
        const options = clusterQueries.detail('99')

        expect(options.queryKey).toEqual(['treecluster', '99'])
        expect(options.queryFn).toBeDefined()
      })

      it('calls clusterApi.getCluster with correct id', async () => {
        const mockCluster = {
          id: 'cluster-uuid-1',
          name: 'Test Cluster',
        } as unknown as TreeCluster
        // eslint-disable-next-line @typescript-eslint/unbound-method
        vi.mocked(clusterApi.getCluster).mockResolvedValueOnce(mockCluster)

        const options = clusterQueries.detail('cluster-uuid-1')
        const result = await options.queryFn!({} as never)

        // eslint-disable-next-line @typescript-eslint/unbound-method
        expect(clusterApi.getCluster).toHaveBeenCalledWith({ clusterId: 'cluster-uuid-1' })
        expect(result).toEqual(mockCluster)
      })
    })
  })
})
