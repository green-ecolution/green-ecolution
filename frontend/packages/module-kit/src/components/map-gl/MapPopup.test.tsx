import { describe, expect, it, vi } from 'vitest'
import { render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import MapPopup from './MapPopup'

describe('MapPopup', () => {
  it('names the region, shows the title and closes through the close button', async () => {
    const onClose = vi.fn()
    render(
      <MapPopup label="Behälter 12 auf der Karte" title="Behälter 12" onClose={onClose}>
        <p>Inhalt</p>
      </MapPopup>,
    )

    expect(screen.getByRole('region', { name: 'Behälter 12 auf der Karte' })).toBeInTheDocument()
    expect(screen.getByRole('heading', { name: 'Behälter 12' })).toBeInTheDocument()
    expect(screen.getByText('Inhalt')).toBeInTheDocument()

    await userEvent.click(screen.getByRole('button', { name: 'Schließen' }))
    expect(onClose).toHaveBeenCalledOnce()
  })
})
