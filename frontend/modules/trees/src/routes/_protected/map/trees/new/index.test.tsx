import type { ComponentType, ReactNode } from 'react'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { screen, waitFor } from '@testing-library/react'
import { server } from '@green-ecolution/module-kit/testing/mocks/server'
import { renderInRouter } from '@green-ecolution/module-kit/testing/router'
import { TREE_FIRST_ID, TREE_SECOND_ID, treeHandlers } from '../../../../../testing/trees'
import { activateModules } from '../../../../../testing/probeTask'

vi.stubEnv('VITE_AUTH_BYPASS', 'true')

const { layerIds } = vi.hoisted(() => ({ layerIds: [] as string[] }))

vi.mock('@tanstack/react-router', async (importOriginal) => ({
  ...(await importOriginal<object>()),
  createFileRoute: () => (options: Record<string, unknown>) => ({ options }),
}))
vi.mock('@green-ecolution/module-kit/components/map-gl/layers/usePointLayer', () => ({
  usePointLayer: ({ id }: { id: string }) => layerIds.push(id),
}))
vi.mock('@green-ecolution/module-kit/components/map-gl/hooks/useViewportBBox', () => ({
  default: () => ({ swLat: 54, swLng: 9, neLat: 55, neLng: 10 }),
}))
vi.mock('@green-ecolution/module-kit/components/map-gl/useMapView', async (importOriginal) => ({
  ...(await importOriginal<object>()),
  useMapZoom: () => 18,
}))
vi.mock('@green-ecolution/module-kit/components/map-gl/MapPlacement', () => ({
  default: () => null,
}))
vi.mock('@green-ecolution/module-kit/components/map-gl/MapPanel', () => ({
  default: ({ children }: { children: ReactNode }) => <div>{children}</div>,
}))
vi.mock('@green-ecolution/module-kit/modules/registry', async () => {
  const { probeTreeTask } = await import('../../../../../testing/probeTask')
  return {
    sortManifests: (manifests: unknown[]) => manifests,
    moduleManifests: [probeTreeTask()],
  }
})

const { Route } = await import('./index')
const NewTree = Route.options.component as ComponentType

describe('/map/trees/new', () => {
  beforeEach(() => {
    layerIds.length = 0
    server.use(...treeHandlers)
  })

  it('draws the neighbouring trees as context without a task layer', async () => {
    activateModules()
    renderInRouter(<NewTree />)

    await waitFor(() => expect(layerIds).toContain('gec-context-trees'))
    expect(screen.queryByText(/chore-layer/)).not.toBeInTheDocument()
  })

  it('draws the layer of an active task below the context trees', async () => {
    activateModules('chore')
    renderInRouter(<NewTree />)

    expect(
      await screen.findByText(
        `chore-layer:54.00000,9.00000,55.00000,10.00000:${TREE_FIRST_ID},${TREE_SECOND_ID}:before-gec-context-trees`,
      ),
    ).toBeInTheDocument()
  })
})
