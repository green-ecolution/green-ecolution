import { describe, it, expect, vi, beforeEach } from 'vitest'
import type { ReactNode } from 'react'
import userEvent from '@testing-library/user-event'
import type { BinResponse } from '@green-ecolution/backend-client'
import { render, screen } from '@green-ecolution/module-kit/testing/utils'
import type { Permissions } from '@green-ecolution/module-kit/lib/auth/permissions'
import useFormDraftStore from '@green-ecolution/module-kit/store/form/formDraftStore'
import { answerFillStates, bin, fillState } from '../../testing/bins'
import SuggestionsColumn from './SuggestionsColumn'

const permissions = vi.fn((): Permissions => new Set<string>())
vi.mock('@green-ecolution/module-kit/lib/auth/usePermissions', () => ({
  usePermissions: () => permissions(),
}))

const navigate = vi.fn().mockResolvedValue(undefined)
vi.mock('@tanstack/react-router', () => ({
  useNavigate: () => navigate,
  Link: ({ children }: { children: ReactNode }) => <a href="/">{children}</a>,
}))

const listBins = vi.fn<() => Promise<BinResponse[]>>()
vi.mock('@green-ecolution/module-bins/public', async () =>
  (await import('../../testing/bins')).binsPublicMock(() => listBins()),
)

const fullBin = bin('b1', 'B-0001')

vi.stubEnv('VITE_AUTH_BYPASS', 'true')

describe('waste SuggestionsColumn', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    useFormDraftStore.getState().clearAllFormDrafts()
    permissions.mockReturnValue(new Set<string>())
    listBins.mockResolvedValue([fullBin])
    answerFillStates(() => ({ b1: fillState('full', 92) }))
  })

  it('suggestions_list_the_full_bins_from_the_states', async () => {
    listBins.mockResolvedValue([fullBin, bin('b2', 'B-0002'), bin('b3', 'B-0003')])
    const requests = answerFillStates(() => ({
      b1: fillState('full', 92),
      b2: fillState('normal', 40),
      b3: fillState('full', 81),
    }))
    render(<SuggestionsColumn />)

    expect(await screen.findByText('B-0001')).toBeInTheDocument()
    expect(await screen.findByText('B-0003')).toBeInTheDocument()
    expect(screen.queryByText('B-0002')).not.toBeInTheDocument()
    expect(screen.getByText('Voll · 92 %')).toBeInTheDocument()
    const header = screen.getByRole('heading', { name: 'Volle Behälter' }).parentElement
    expect(header).toHaveTextContent('2')
    expect(requests).toEqual([['b1', 'b2', 'b3']])
  })

  it('leaves out a full bin the states do not answer', async () => {
    listBins.mockResolvedValue([fullBin, bin('b2', 'B-0002')])
    answerFillStates(() => ({ b1: fillState('full', 92) }))
    render(<SuggestionsColumn />)

    expect(await screen.findByText('B-0001')).toBeInTheDocument()
    expect(screen.queryByText('B-0002')).not.toBeInTheDocument()
  })

  it('says so when no bin is full', async () => {
    answerFillStates(() => ({ b1: fillState('normal', 40) }))
    render(<SuggestionsColumn />)

    expect(await screen.findByText('Aktuell ist kein Behälter voll.')).toBeInTheDocument()
  })

  it('offers a retry when the states cannot be loaded', async () => {
    answerFillStates(() => new Response(null, { status: 500 }))
    render(<SuggestionsColumn />)

    expect(
      await screen.findByText(/Die vollen Behälter konnten nicht geladen werden/),
    ).toBeInTheDocument()
  })

  it('offers no selection without collection_plan:create', async () => {
    permissions.mockReturnValue(new Set(['collection_plan:read', 'waste_bin:read']))
    render(<SuggestionsColumn />)

    expect(await screen.findByText('B-0001')).toBeInTheDocument()
    expect(screen.queryByRole('checkbox')).not.toBeInTheDocument()
    expect(screen.queryByRole('button', { name: /leerungstour/i })).not.toBeInTheDocument()
  })

  it('starts a collection tour with the selected bins', async () => {
    const user = userEvent.setup()
    permissions.mockReturnValue(new Set(['collection_plan:create']))
    render(<SuggestionsColumn />)

    const bundle = await screen.findByRole('button', { name: /zu leerungstour bündeln/i })
    expect(bundle).toBeDisabled()

    await user.click(screen.getByRole('checkbox', { name: 'B-0001 für Leerungstour auswählen' }))
    await user.click(screen.getByRole('button', { name: /zu leerungstour bündeln/i }))

    expect(useFormDraftStore.getState().formDrafts['plan-create']?.data).toMatchObject({
      module: 'waste',
      stopIds: ['b1'],
    })
    expect(navigate).toHaveBeenCalledWith({ to: '/plans/new', search: { module: 'waste' } })
  })
})
