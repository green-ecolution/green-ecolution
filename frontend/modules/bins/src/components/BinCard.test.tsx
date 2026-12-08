import { describe, expect, it, vi } from 'vitest'
import { screen } from '@testing-library/react'
import { renderInRouter } from '@green-ecolution/module-kit/testing/router'
import type { ContributedStates } from '@green-ecolution/module-kit/components/general/objects/useContributedStates'
import { BIN_FIRST_ID, binFixtures } from '../testing/bins'
import BinCard from './BinCard'

vi.stubEnv('VITE_AUTH_BYPASS', 'true')

const noStates: ContributedStates = new Map()

describe('BinCard', () => {
  it('links to the bin and shows number and volume', async () => {
    renderInRouter(<BinCard bin={binFixtures[0]} states={noStates} />)

    const link = await screen.findByRole('link')
    expect(link).toHaveAttribute('href', `/bins/${BIN_FIRST_ID}`)
    expect(link).toHaveTextContent('B-0042')
    expect(link).toHaveTextContent('1100 l')
  })

  it('names the sensor when one is attached', async () => {
    renderInRouter(<BinCard bin={binFixtures[0]} states={noStates} />)
    expect(await screen.findByText('eui-a84041000181c2f1')).toBeInTheDocument()
  })

  it('says so when no sensor is attached', async () => {
    renderInRouter(<BinCard bin={binFixtures[1]} states={noStates} />)
    expect(await screen.findByText('Kein Sensor')).toBeInTheDocument()
  })
})
