import { describe, it, expect, vi, beforeEach } from 'vitest'
import { render, screen, waitFor } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { Suspense, type ReactNode } from 'react'
import { Toaster } from '@green-ecolution/ui'
import { PlanStatus } from '@green-ecolution/backend-client'
import type { PlanResponse } from '@green-ecolution/module-kit/api/backendApi'
import type { OutcomeInputProps } from '@green-ecolution/module-kit/modules/types'
import { probeManifest } from '@green-ecolution/module-kit/testing/planningManifest'
import PlanStatusUpdate, { CancelPlan } from './PlanStatusUpdate'

const getPlan = vi.fn<(...args: unknown[]) => Promise<unknown>>()
const updatePlan = vi.fn<(...args: unknown[]) => Promise<unknown>>()
vi.mock('@green-ecolution/module-kit/api/backendApi', async (importOriginal) => {
  const actual = await importOriginal<typeof import('@green-ecolution/module-kit/api/backendApi')>()
  return {
    ...actual,
    planApi: {
      ...actual.planApi,
      getPlan: (...args: unknown[]) => getPlan(...args),
      updatePlan: (...args: unknown[]) => updatePlan(...args),
    },
  }
})
const OutcomeInput = ({ onChange }: OutcomeInputProps) => (
  <button
    type="button"
    onClick={() => onChange([{ stop: CLUSTER_ID, completed: true, amount: 300 }], true)}
  >
    Menge melden
  </button>
)
let planModuleActive = true
vi.mock('@green-ecolution/module-kit/modules/useActiveModules', () => ({
  useActiveModules: () => ({
    manifests: planModuleActive ? [probeManifest('alpha', { OutcomeInput })] : [],
    isActive: () => planModuleActive,
  }),
}))
vi.mock('@tanstack/react-router', () => ({
  useNavigate: () => vi.fn().mockResolvedValue(undefined),
  useRouter: () => ({ invalidate: vi.fn().mockResolvedValue(undefined) }),
  Link: ({ children }: { children: ReactNode }) => <a>{children}</a>,
}))

const PLAN_ID = '0190a8e9-7c4f-7000-8000-000000000001'
const CLUSTER_ID = '0190a8e9-7c4f-7000-8000-000000000010'
const VEHICLE_ID = '0190a8e9-7c4f-7000-8000-000000000020'

const HIDDEN_ID = '0190a8e9-7c4f-7000-8000-000000000011'

const mockPlanResponse = {
  id: PLAN_ID,
  module: 'alpha',
  date: '2026-03-01T00:00:00Z',
  status: PlanStatus.Active,
  stops: [CLUSTER_ID, HIDDEN_ID],
  outcomes: [{ stop: CLUSTER_ID, completed: false, amount: null }],
  transporterCapacityUsed: true,
  totalDemand: 0,
  transporter: { id: VEHICLE_ID },
} as unknown as PlanResponse

describe('CancelPlan', () => {
  const mockOnSubmit = vi.fn()

  beforeEach(() => {
    vi.clearAllMocks()
  })

  it('save button is disabled initially with empty note', async () => {
    render(<CancelPlan onSubmit={mockOnSubmit} />)

    await waitFor(() => {
      expect(screen.getByRole('button', { name: /speichern/i })).toBeDisabled()
    })
  })

  it('save button is enabled after typing a cancellation note', async () => {
    const user = userEvent.setup()

    render(<CancelPlan onSubmit={mockOnSubmit} />)

    const textarea = screen.getByPlaceholderText(/warum wurde der einsatzplan abgebrochen/i)
    await user.type(textarea, 'Schlechtes Wetter')

    await waitFor(() => {
      expect(screen.getByRole('button', { name: /speichern/i })).toBeEnabled()
    })
  })
})

function createWrapper() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false, throwOnError: false } },
  })
  return ({ children }: { children: ReactNode }) => (
    <QueryClientProvider client={queryClient}>
      <Suspense fallback={<p>lädt</p>}>{children}</Suspense>
      <Toaster />
    </QueryClientProvider>
  )
}

describe('PlanStatusUpdate — Nicht angetreten', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    getPlan.mockResolvedValue(mockPlanResponse)
  })

  const selectNotCompleted = async (user: ReturnType<typeof userEvent.setup>) => {
    render(<PlanStatusUpdate planId={PLAN_ID} />, { wrapper: createWrapper() })

    const trigger = await screen.findByRole('combobox', { name: /status des einsatzplans/i })
    await user.click(trigger)
    await user.click(await screen.findByRole('option', { name: /nicht angetreten/i }))
  }

  it('asks for a reason instead of saving straight away', async () => {
    const user = userEvent.setup()
    await selectNotCompleted(user)

    const textarea = await screen.findByPlaceholderText(
      /warum wurde der einsatzplan nicht angetreten/i,
    )
    expect(textarea).toBeInTheDocument()
    expect(screen.getByRole('button', { name: /speichern/i })).toBeDisabled()
  })

  it('submits the reason as cancellationNote', async () => {
    const user = userEvent.setup()
    updatePlan.mockResolvedValueOnce({ ...mockPlanResponse })
    await selectNotCompleted(user)

    const textarea = await screen.findByPlaceholderText(
      /warum wurde der einsatzplan nicht angetreten/i,
    )
    await user.type(textarea, 'Fahrzeug defekt')
    await user.click(screen.getByRole('button', { name: /speichern/i }))

    await waitFor(() => expect(updatePlan).toHaveBeenCalledTimes(1))
    const [payload] = updatePlan.mock.calls[0] as [
      {
        planId: string
        planUpdateRequest: { status: string; cancellationNote: string; stops: string[] }
      },
    ]
    expect(payload.planId).toBe(PLAN_ID)
    expect(payload.planUpdateRequest.status).toBe(PlanStatus.NotCompleted)
    expect(payload.planUpdateRequest.cancellationNote).toBe('Fahrzeug defekt')
    expect(payload.planUpdateRequest.stops).toEqual([CLUSTER_ID, HIDDEN_ID])
  })
})

describe('PlanStatusUpdate — Beendet', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    planModuleActive = true
    getPlan.mockResolvedValue(mockPlanResponse)
  })

  it('explains why a plan of an inactive module cannot be finished', async () => {
    planModuleActive = false
    const user = userEvent.setup()
    render(<PlanStatusUpdate planId={PLAN_ID} />, { wrapper: createWrapper() })

    await user.click(await screen.findByRole('combobox', { name: /status des einsatzplans/i }))
    await user.click(await screen.findByRole('option', { name: /beendet/i }))

    expect(
      screen.getByText(/modul dieses einsatzplans ist für deine organisation nicht aktiv/i),
    ).toBeInTheDocument()
    expect(screen.queryByRole('button', { name: /speichern/i })).not.toBeInTheDocument()
  })

  it('finishes with the outcomes of the plan module and completes the hidden stops', async () => {
    const user = userEvent.setup()
    updatePlan.mockResolvedValueOnce({ ...mockPlanResponse })
    render(<PlanStatusUpdate planId={PLAN_ID} />, { wrapper: createWrapper() })

    await user.click(await screen.findByRole('combobox', { name: /status des einsatzplans/i }))
    await user.click(await screen.findByRole('option', { name: /beendet/i }))
    expect(screen.getByRole('button', { name: /speichern/i })).toBeDisabled()

    await user.click(await screen.findByRole('button', { name: 'Menge melden' }))
    await user.click(screen.getByRole('button', { name: /speichern/i }))

    await waitFor(() => expect(updatePlan).toHaveBeenCalledTimes(1))
    const [payload] = updatePlan.mock.calls[0] as [
      { planUpdateRequest: { status: string; outcomes: unknown[] } },
    ]
    expect(payload.planUpdateRequest.status).toBe(PlanStatus.Finished)
    expect(payload.planUpdateRequest.outcomes).toEqual([
      { stop: CLUSTER_ID, completed: true, amount: 300 },
      { stop: HIDDEN_ID, completed: true, amount: null },
    ])
  })
})
