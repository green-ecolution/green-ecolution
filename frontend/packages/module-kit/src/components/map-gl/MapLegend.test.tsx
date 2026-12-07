import { describe, it, expect, afterEach } from 'vitest'
import { cleanup, render, screen, userEvent } from '../../testing/utils'
import MapLegend from './MapLegend'

afterEach(cleanup)

const sections = [
  {
    heading: 'Status',
    groups: [
      [
        { label: 'Rot', color: '#f00' },
        { label: 'Grün', color: '#0f0' },
      ],
      [{ label: 'Unbekannt', color: '#999' }],
    ],
  },
]

describe('MapLegend', () => {
  it('is collapsed by default', () => {
    render(<MapLegend sections={sections} />)
    expect(screen.getByRole('button', { name: 'Legende anzeigen' })).toBeInTheDocument()
    expect(screen.queryByRole('region', { name: 'Legende' })).not.toBeInTheDocument()
  })

  it('shows the heading and every row when expanded', async () => {
    render(<MapLegend sections={sections} />)
    await userEvent.click(screen.getByRole('button', { name: 'Legende anzeigen' }))
    expect(screen.getByRole('region', { name: 'Legende' })).toBeInTheDocument()
    for (const text of ['Status', 'Rot', 'Grün', 'Unbekannt']) {
      expect(screen.getByText(text)).toBeInTheDocument()
    }
  })

  it('collapses again via the toggle button', async () => {
    render(<MapLegend sections={sections} />)
    await userEvent.click(screen.getByRole('button', { name: 'Legende anzeigen' }))
    await userEvent.click(screen.getByRole('button', { name: 'Legende ausblenden' }))
    expect(screen.queryByText('Status')).not.toBeInTheDocument()
  })

  it('collapses when clicking outside', async () => {
    render(
      <div>
        <MapLegend sections={sections} />
        <button>Außerhalb</button>
      </div>,
    )
    await userEvent.click(screen.getByRole('button', { name: 'Legende anzeigen' }))
    await userEvent.click(screen.getByRole('button', { name: 'Außerhalb' }))
    expect(screen.queryByText('Status')).not.toBeInTheDocument()
  })

  it('renders nothing without sections', () => {
    render(<MapLegend sections={[]} />)
    expect(screen.queryByRole('button')).not.toBeInTheDocument()
  })
})
