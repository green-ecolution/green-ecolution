import { describe, expect, it } from 'vitest'
import { render, screen } from '@green-ecolution/module-kit/testing/utils'
import { fillState } from '../testing/bins'
import BinFillSection from './BinFillSection'

describe('BinFillSection', () => {
  it('shows the level, the last measurement and the last emptying', () => {
    render(
      <BinFillSection
        state={{
          ...fillState('full', 85),
          fillMeasuredAt: '2026-12-01T10:30:00Z',
          lastEmptiedAt: '2026-11-20T08:00:00Z',
        }}
      />,
    )

    expect(screen.getByRole('heading', { name: 'Füllstand' })).toBeInTheDocument()
    expect(screen.getByText('85 %')).toBeInTheDocument()
    expect(screen.getByText(/01\.12\.2026/)).toBeInTheDocument()
    expect(screen.getByText(/20\.11\.2026/)).toBeInTheDocument()
  })

  it('says so when the bin was never measured nor emptied', () => {
    render(<BinFillSection state={fillState('unknown')} />)

    expect(screen.getAllByText('Noch keine Messung')).toHaveLength(2)
    expect(screen.getByText('Noch nicht geleert')).toBeInTheDocument()
  })

  it('renders nothing without a state', () => {
    render(<BinFillSection />)
    expect(screen.queryByRole('heading')).not.toBeInTheDocument()
  })
})
