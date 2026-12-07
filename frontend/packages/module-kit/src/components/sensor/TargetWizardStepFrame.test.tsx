import { describe, expect, it, vi } from 'vitest'
import type { ComponentProps } from 'react'
import { render, screen, userEvent } from '../../testing/utils'
import TargetWizardStepFrame from './TargetWizardStepFrame'

const texts = {
  title: 'common:actions.save',
  description: 'common:actions.archive',
  relocate: 'common:actions.delete',
  locating: 'common:actions.next',
} as const

const fix = {
  latitude: 54.7,
  longitude: 9.4,
  accuracy: 12,
  altitude: null,
  altitudeAccuracy: null,
  heading: null,
  speed: null,
  timestamp: 0,
}

const element = (props: Partial<ComponentProps<typeof TargetWizardStepFrame>> = {}) => (
  <TargetWizardStepFrame
    position={null}
    geolocationStatus="requesting"
    geolocationError={null}
    onRelocate={vi.fn()}
    texts={texts}
    {...props}
  >
    <p>content</p>
  </TargetWizardStepFrame>
)

describe('TargetWizardStepFrame', () => {
  it('renders header texts and children', () => {
    render(element())
    expect(screen.getByRole('heading', { level: 1, name: 'Speichern' })).toBeInTheDocument()
    expect(screen.getByText('Archivieren')).toBeInTheDocument()
    expect(screen.getByText('content')).toBeInTheDocument()
  })

  it('shows the status line while locating', () => {
    render(element())
    expect(screen.getByRole('status')).toHaveTextContent('Weiter')
    expect(screen.queryByLabelText(/GPS-Genauigkeit/)).not.toBeInTheDocument()
    expect(screen.queryByRole('button', { name: 'Löschen' })).not.toBeInTheDocument()
  })

  it('shows the accuracy row with a position and relocates on click', async () => {
    const onRelocate = vi.fn()
    render(element({ position: fix, geolocationStatus: 'watching', onRelocate }))
    expect(screen.queryByText('Weiter')).not.toBeInTheDocument()
    expect(screen.getByLabelText(/GPS-Genauigkeit/)).toBeInTheDocument()
    await userEvent.click(screen.getByRole('button', { name: 'Löschen' }))
    expect(onRelocate).toHaveBeenCalledOnce()
  })

  it.each(['denied', 'error'] as const)('offers a retry for %s', async (status) => {
    const onRelocate = vi.fn()
    render(element({ geolocationStatus: status, geolocationError: 'boom', onRelocate }))
    expect(screen.queryByRole('status')).not.toBeInTheDocument()
    await userEvent.click(screen.getByRole('button', { name: 'Erneut versuchen' }))
    expect(onRelocate).toHaveBeenCalledOnce()
  })

  it('offers no retry for unsupported', () => {
    render(element({ geolocationStatus: 'unsupported' }))
    expect(screen.queryByRole('status')).not.toBeInTheDocument()
    expect(screen.queryByRole('button')).not.toBeInTheDocument()
  })
})
