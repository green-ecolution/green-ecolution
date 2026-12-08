import { Suspense } from 'react'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { render, screen, userEvent } from '@green-ecolution/module-kit/testing/utils'
import type { GeolocationFix } from '@green-ecolution/module-kit/hooks/useGeolocation'
import { binApi } from '../../../api/client'
import { binFixtures } from '../../../testing/bins'
import SensorBinStep from './SensorBinStep'

vi.stubEnv('VITE_AUTH_BYPASS', 'true')

vi.mock('@green-ecolution/module-kit/components/geolocation/LocationMapPreview', () => ({
  default: () => <div data-testid="location-map-preview" />,
}))

// Closest to B-0043 (54.7801, 9.4402), the fixture B-0042 lies further north-west.
const fix: GeolocationFix = {
  latitude: 54.78,
  longitude: 9.44,
  accuracy: 7.5,
  altitude: null,
  altitudeAccuracy: null,
  heading: null,
  speed: null,
  timestamp: 1_710_000_000_000,
}

const renderStep = (props: Partial<React.ComponentProps<typeof SensorBinStep>> = {}) =>
  render(
    // The contributions suspend while the active modules load.
    <Suspense fallback={null}>
      <SensorBinStep
        position={fix}
        geolocationStatus="watching"
        geolocationError={null}
        current={undefined}
        onSelect={vi.fn()}
        onRelocate={vi.fn()}
        {...props}
      />
    </Suspense>,
  )

describe('SensorBinStep', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
    vi.spyOn(binApi, 'listBinsFiltered').mockResolvedValue({
      data: binFixtures,
      pagination: { currentPage: 1, perPage: 100, totalPages: 1, totalRecords: 2 },
    })
  })

  it('lists the bins nearest to the position first', async () => {
    renderStep()

    const rows = await screen.findAllByRole('button', { name: /B-004/ })
    expect(rows.map((row) => /B-\d{4}/.exec(row.textContent ?? '')?.[0])).toEqual([
      'B-0043',
      'B-0042',
    ])
  })

  it('hands the picked bin to the core as a selected target', async () => {
    const onSelect = vi.fn()
    renderStep({ onSelect })

    await userEvent.click(await screen.findByRole('button', { name: /B-0043/ }))

    expect(onSelect).toHaveBeenCalledWith({
      target: { module: 'bins', kind: 'bin', id: binFixtures[1].id },
      label: 'B-0043',
    })
  })

  it('keeps the search reachable without a position', async () => {
    renderStep({ position: null, geolocationStatus: 'denied' })

    expect(await screen.findByText(/Standortzugriff verweigert/i)).toBeInTheDocument()
    await userEvent.type(await screen.findByRole('searchbox'), '0042')
    expect(screen.queryByRole('button', { name: /B-0043/ })).not.toBeInTheDocument()
    expect(screen.getByRole('button', { name: /B-0042/ })).toBeInTheDocument()
  })
})
