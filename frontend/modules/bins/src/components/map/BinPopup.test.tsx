import { beforeEach, describe, expect, it, vi } from 'vitest'
import { screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { server } from '@green-ecolution/module-kit/testing/mocks/server'
import { renderInRouter } from '@green-ecolution/module-kit/testing/router'
import { BIN_FIRST_ID, binFixtures, binHandlers } from '../../testing/bins'
import BinPopup, { BinPopupView } from './BinPopup'

vi.stubEnv('VITE_AUTH_BYPASS', 'true')

// The real session needs OIDC settings the test environment does not have.
vi.mock('@green-ecolution/module-kit/lib/auth/session', () => ({
  getAuthSession: () => ({ getAccessToken: () => Promise.resolve(null) }),
}))

describe('BinPopupView', () => {
  it('shows number and a link to the detail page', async () => {
    renderInRouter(<BinPopupView bin={binFixtures[0]} onClose={() => undefined} />)

    expect(await screen.findByRole('heading', { name: 'Behälter B-0042' })).toBeInTheDocument()
    expect(screen.getByRole('link', { name: 'Zum Behälter' })).toHaveAttribute(
      'href',
      `/bins/${BIN_FIRST_ID}`,
    )
  })

  it('reports a close click', async () => {
    const onClose = vi.fn()
    renderInRouter(<BinPopupView bin={binFixtures[0]} onClose={onClose} />)

    await userEvent.click(await screen.findByRole('button', { name: 'Schließen' }))
    expect(onClose).toHaveBeenCalledOnce()
  })
})

describe('BinPopup', () => {
  beforeEach(() => {
    server.use(...binHandlers)
  })

  it('loads and shows the bin', async () => {
    renderInRouter(<BinPopup binId={BIN_FIRST_ID} onClose={() => undefined} />)

    expect(await screen.findByRole('heading', { name: 'Behälter B-0042' })).toBeInTheDocument()
  })

  it('says the bin was not found for an id that is no uuid', async () => {
    const onClose = vi.fn()
    renderInRouter(<BinPopup binId="not-a-uuid" onClose={onClose} />)

    expect(await screen.findByText('Behälter nicht gefunden')).toBeInTheDocument()
    await userEvent.click(screen.getByRole('button', { name: 'Schließen' }))
    expect(onClose).toHaveBeenCalledOnce()
  })

  it('says the bin was not found when the API answers 404', async () => {
    renderInRouter(
      <BinPopup binId="0190a8e9-7c4f-7000-8000-00000000beef" onClose={() => undefined} />,
    )

    expect(await screen.findByText('Behälter nicht gefunden')).toBeInTheDocument()
  })
})
