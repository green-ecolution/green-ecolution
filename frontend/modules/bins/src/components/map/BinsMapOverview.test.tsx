import { beforeEach, describe, expect, it, vi } from 'vitest'
import { waitFor } from '@testing-library/react'
import { http, HttpResponse } from 'msw'
import type { MapColoring } from '@green-ecolution/module-kit/components/map-gl/coloring'
import type { MapPoint } from '@green-ecolution/module-kit/components/map-gl/layers/usePointLayer'
import { server } from '@green-ecolution/module-kit/testing/mocks/server'
import { API_BASE } from '@green-ecolution/module-kit/testing/api'
import { renderInRouter } from '@green-ecolution/module-kit/testing/router'
import { BIN_FIRST_ID, BIN_SECOND_ID, binHandlers } from '../../testing/bins'
import { activateModules } from '../../testing/probeTask'
import { neutralColoring } from '../../lib/mapStyle'

vi.stubEnv('VITE_AUTH_BYPASS', 'true')

interface LayerOptions {
  id: string
  points: MapPoint[]
  coloring: MapColoring
}

const { layerCalls } = vi.hoisted(() => ({ layerCalls: [] as unknown[] }))

vi.mock('@green-ecolution/module-kit/components/map-gl/layers/usePointLayer', () => ({
  usePointLayer: (options: unknown) => layerCalls.push(options),
}))
vi.mock('@green-ecolution/module-kit/components/map-gl/MapBackgroundClick', () => ({
  default: () => null,
}))
vi.mock('@green-ecolution/module-kit/components/map-gl/hooks/useViewportBBox', () => ({
  default: () => ({ swLat: 54, swLng: 9, neLat: 55, neLng: 10 }),
}))
vi.mock('../../lib/mapSearch', () => ({ useBinsMapSearch: () => ({}) }))

vi.mock('@green-ecolution/module-kit/modules/registry', async () => {
  const { probeBinTask } = await import('../../testing/probeTask')
  return {
    sortManifests: (manifests: unknown[]) => manifests,
    moduleManifests: [probeBinTask()],
  }
})

const { default: BinsMapOverview } = await import('./BinsMapOverview')

const lastLayer = () => layerCalls[layerCalls.length - 1] as LayerOptions

describe('BinsMapOverview', () => {
  beforeEach(() => {
    layerCalls.length = 0
    server.use(...binHandlers)
  })

  it('the_map_colors_bins_neutral_without_a_task', async () => {
    activateModules()
    renderInRouter(<BinsMapOverview />)

    await waitFor(() => expect(lastLayer()?.points).toHaveLength(2))
    expect(lastLayer().coloring).toBe(neutralColoring)
    expect(
      lastLayer().points.every(({ properties }) => !('choreStatus' in (properties ?? {}))),
    ).toBe(true)
  })

  it('colors the bins by the state of an active task', async () => {
    activateModules('chore')
    server.use(
      http.get(`${API_BASE}/v1/chore/items/states`, () =>
        HttpResponse.json({ [BIN_FIRST_ID]: { status: 'late' } }),
      ),
    )
    renderInRouter(<BinsMapOverview />)

    await waitFor(() =>
      expect(
        lastLayer()?.points.find(({ id }) => id === BIN_FIRST_ID)?.properties?.choreStatus,
      ).toBe('late'),
    )
    expect(lastLayer().coloring.property).toBe('choreStatus')
    expect(lastLayer().points.find(({ id }) => id === BIN_SECOND_ID)?.properties?.choreStatus).toBe(
      'unknown',
    )
  })
})
