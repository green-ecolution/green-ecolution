import { Suspense, type ComponentType, type ReactNode } from 'react'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { screen } from '@testing-library/react'
import { server } from '@green-ecolution/module-kit/testing/mocks/server'
import { renderInRouter } from '@green-ecolution/module-kit/testing/router'
import { TREE_FIRST_ID, TREE_SECOND_ID, treeHandlers } from '../../../../../../testing/trees'
import { activateModules } from '../../../../../../testing/probeTask'

vi.stubEnv('VITE_AUTH_BYPASS', 'true')

vi.mock('@tanstack/react-router', async (importOriginal) => ({
  ...(await importOriginal<object>()),
  createFileRoute: () => (options: Record<string, unknown>) => ({
    options,
    useParams: () => ({ treeId: '0190a8e9-7c4f-7000-8000-00000000a001' }),
  }),
}))
vi.mock('@green-ecolution/module-kit/components/map-gl/layers/usePointLayer', () => ({
  usePointLayer: () => undefined,
}))
vi.mock('@green-ecolution/module-kit/components/map-gl/hooks/useViewportBBox', () => ({
  default: () => ({ swLat: 54, swLng: 9, neLat: 55, neLng: 10 }),
}))
vi.mock('@green-ecolution/module-kit/components/map-gl/useMapView', async (importOriginal) => ({
  ...(await importOriginal<object>()),
  useMapZoom: () => 18,
}))
vi.mock('@green-ecolution/module-kit/lib/auth/useHasPermission', () => ({
  useHasPermission: () => false,
}))
vi.mock('@green-ecolution/module-kit/components/map-gl/MapContext', async (importOriginal) => ({
  ...(await importOriginal<object>()),
  useMaplibreMap: () => ({ style: undefined }),
}))
vi.mock('@green-ecolution/module-kit/components/map-gl/DraggableMarker', () => ({
  default: () => null,
}))
vi.mock('@green-ecolution/module-kit/components/map-gl/MapPanel', () => ({
  default: ({ children }: { children: ReactNode }) => <div>{children}</div>,
}))
vi.mock('@green-ecolution/module-kit/modules/registry', async () => {
  const { probeTreeTask } = await import('../../../../../../testing/probeTask')
  return {
    sortManifests: (manifests: unknown[]) => manifests,
    moduleManifests: [probeTreeTask()],
  }
})

const { Route } = await import('./index')
const EditTreeOnMap = Route.options.component as ComponentType

describe('/map/trees/edit/$treeId', () => {
  beforeEach(() => {
    server.use(...treeHandlers)
  })

  it('draws the layer of an active task below the context trees', async () => {
    activateModules('chore')
    renderInRouter(
      <Suspense fallback={null}>
        <EditTreeOnMap />
      </Suspense>,
    )

    expect(
      await screen.findByText(
        `chore-layer:54.00000,9.00000,55.00000,10.00000:${TREE_FIRST_ID},${TREE_SECOND_ID}:before-gec-context-trees`,
      ),
    ).toBeInTheDocument()
  })
})
