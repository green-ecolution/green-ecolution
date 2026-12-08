import { beforeEach, describe, expect, it, vi } from 'vitest'
import { screen } from '@testing-library/react'
import type { SensorResponse } from '@green-ecolution/backend-client'
import { binApi } from '../../api/client'
import { renderInRouter } from '@green-ecolution/module-kit/testing/router'
import { BIN_FIRST_ID, binFixtures } from '../../testing/bins'
import BinPlacement from './BinPlacement'

vi.stubEnv('VITE_AUTH_BYPASS', 'true')

vi.mock('@green-ecolution/module-kit/components/map-gl/MapPreview', () => ({
  default: ({ children }: { children?: React.ReactNode }) => (
    <div data-testid="map">{children}</div>
  ),
}))
vi.mock('@green-ecolution/module-kit/components/map-gl/SensorMarker', () => ({
  default: () => null,
}))

const sensor = {
  id: 'eui-1',
  target: { module: 'bins', kind: 'bin', id: BIN_FIRST_ID },
  location: { latitude: 54.78, longitude: 9.43 },
} as unknown as SensorResponse

describe('BinPlacement', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
    vi.spyOn(binApi, 'getBin').mockResolvedValue(binFixtures[0])
  })

  it('links to the bin the sensor sits at', async () => {
    renderInRouter(<BinPlacement sensor={sensor} />)

    const link = await screen.findByRole('link')
    expect(link).toHaveAttribute('href', `/bins/${BIN_FIRST_ID}`)
    expect(link).toHaveTextContent('B-0042')
    expect(link).toHaveTextContent('1100 l')
  })

  it('draws the map and the core’s coordinates panel', async () => {
    renderInRouter(
      <BinPlacement sensor={sensor}>
        <p>Koordinaten</p>
      </BinPlacement>,
    )

    expect(await screen.findByTestId('map')).toBeInTheDocument()
    expect(screen.getByText('Koordinaten')).toBeInTheDocument()
  })

  it('says so when the bin cannot be loaded', async () => {
    vi.spyOn(binApi, 'getBin').mockRejectedValue(new Error('boom'))
    renderInRouter(<BinPlacement sensor={sensor} />)

    expect(await screen.findByText('Behälter nicht geladen')).toBeInTheDocument()
  })
})
