import { describe, it, expect, vi, beforeEach } from 'vitest'
import userEvent from '@testing-library/user-event'
import type { BinResponse } from '@green-ecolution/backend-client'
import { render, screen, waitFor, within } from '@green-ecolution/module-kit/testing/utils'
import { OBJECT_IDS_MAX } from '@green-ecolution/module-kit/components/general/objects/useContributedStates'
import type { StopPickerProps } from '@green-ecolution/module-kit/modules/types'
import { answerFillStates, bin, fillState } from '../../testing/bins'
import BinStopPicker from './BinStopPicker'

const listBins = vi.fn<() => Promise<BinResponse[]>>()
vi.mock('@green-ecolution/module-bins/public', async () =>
  (await import('../../testing/bins')).binsPublicMock(() => listBins()),
)

const bins = [bin('b1', 'B-0001'), bin('b2', 'B-0002'), bin('b3', 'B-0003')]
const states = {
  b1: fillState('full'),
  b2: fillState('normal'),
  b3: fillState('full'),
}

const props = (overrides: Partial<StopPickerProps> = {}): StopPickerProps => ({
  value: ['b2', 'hidden'],
  onChange: vi.fn(),
  organizationId: undefined,
  error: undefined,
  form: {
    type: 'create',
    planId: undefined,
    transporterId: undefined,
    trailerId: undefined,
    saveDraft: vi.fn(),
  },
  ...overrides,
})

const openDialog = async (user: ReturnType<typeof userEvent.setup>) => {
  await user.click(await screen.findByRole('button', { name: 'Behälter auswählen' }))
  return screen.findByRole('dialog')
}

vi.stubEnv('VITE_AUTH_BYPASS', 'true')

describe('BinStopPicker', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    listBins.mockResolvedValue(bins)
    answerFillStates(() => states)
  })

  it('lists the selected bins the reader can see', async () => {
    render(<BinStopPicker {...props()} />)

    expect(await screen.findByText('B-0002')).toBeInTheDocument()
    expect(screen.queryByText('hidden')).not.toBeInTheDocument()
  })

  it('shows every bin with its fill state in the dialog', async () => {
    const user = userEvent.setup()
    render(<BinStopPicker {...props()} />)

    const dialog = await openDialog(user)

    expect(within(dialog).getByRole('checkbox', { name: /B-0001/ })).not.toBeChecked()
    expect(within(dialog).getByRole('checkbox', { name: /B-0002/ })).toBeChecked()
    expect(await within(dialog).findAllByText('Voll')).toHaveLength(2)
    expect(within(dialog).getByText('Normal')).toBeInTheDocument()
  })

  it('does not offer a bin the states leave out', async () => {
    const user = userEvent.setup()
    listBins.mockResolvedValue([...bins, bin('b4', 'B-0004')])
    render(<BinStopPicker {...props()} />)

    const dialog = await openDialog(user)

    expect(await within(dialog).findByRole('checkbox', { name: /B-0001/ })).toBeInTheDocument()
    expect(within(dialog).queryByRole('checkbox', { name: /B-0004/ })).not.toBeInTheDocument()
  })

  it('requests the states of 1001 bins in two batches and badges every bin', async () => {
    const user = userEvent.setup()
    const many = Array.from({ length: 1001 }, (_, index) => bin(`m${index}`, `M-${index}`))
    listBins.mockResolvedValue(many)
    const requests = answerFillStates((ids) =>
      Object.fromEntries(ids.map((id) => [id, fillState('full')])),
    )
    render(<BinStopPicker {...props({ value: [] })} />)

    const dialog = await openDialog(user)

    await waitFor(() => expect(within(dialog).getAllByRole('checkbox')).toHaveLength(1001))
    // The batches run in parallel, so they may arrive in either order
    expect(requests.map((ids) => ids.length).sort((a, b) => b - a)).toEqual([OBJECT_IDS_MAX, 1])
    expect(within(dialog).getAllByText('Voll')).toHaveLength(1001)
  })

  it('adds exactly the full bins and keeps the stops it cannot show', async () => {
    const user = userEvent.setup()
    const pickerProps = props()
    render(<BinStopPicker {...pickerProps} />)

    const dialog = await openDialog(user)
    const selectFull = within(dialog).getByRole('button', { name: 'Alle vollen auswählen' })
    await waitFor(() => expect(selectFull).toBeEnabled())
    await user.click(selectFull)

    expect(pickerProps.onChange).toHaveBeenLastCalledWith(['b2', 'b1', 'b3', 'hidden'])
  })

  it('removes a bin when it is deselected', async () => {
    const user = userEvent.setup()
    const pickerProps = props()
    render(<BinStopPicker {...pickerProps} />)

    const dialog = await openDialog(user)
    await user.click(within(dialog).getByRole('checkbox', { name: /B-0002/ }))

    expect(pickerProps.onChange).toHaveBeenLastCalledWith(['hidden'])
  })

  it('adds a bin when it is selected', async () => {
    const user = userEvent.setup()
    const pickerProps = props()
    render(<BinStopPicker {...pickerProps} />)

    const dialog = await openDialog(user)
    await user.click(within(dialog).getByRole('checkbox', { name: /B-0003/ }))

    expect(pickerProps.onChange).toHaveBeenLastCalledWith(['b2', 'b3', 'hidden'])
  })

  it('removes a selected bin from the list outside the dialog', async () => {
    const user = userEvent.setup()
    const pickerProps = props()
    render(<BinStopPicker {...pickerProps} />)

    await user.click(await screen.findByRole('button', { name: 'B-0002 entfernen' }))

    expect(pickerProps.onChange).toHaveBeenLastCalledWith(['hidden'])
  })

  it('names the missing bin in its own words', () => {
    render(<BinStopPicker {...props({ value: [], error: 'Wähle mindestens einen Stopp aus.' })} />)

    expect(screen.getByRole('alert')).toHaveTextContent('Wähle mindestens einen Behälter aus.')
  })
})
