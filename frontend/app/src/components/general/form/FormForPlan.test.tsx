import { describe, it, expect, vi, beforeEach } from 'vitest'
import { render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import FormForPlan from './FormForPlan'
import { PlanForm } from '@green-ecolution/module-kit/schema/planSchema'
import { FormProvider, useForm, useWatch } from 'react-hook-form'
import { planDraftResolver } from '@green-ecolution/module-kit/schema/planSchema'
import { ReactNode } from 'react'
import { FORM_VALIDATION_MODE } from '@green-ecolution/module-kit/hooks/form/useEntityForm'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { Toaster } from '@green-ecolution/ui'
import type { Vehicle, User } from '@green-ecolution/module-kit/api/backendApi'
import {
  PlanStatus,
  VehicleType,
  DrivingLicense,
  VehicleAvailability,
  VehicleStatus,
  type StartPointResponse,
} from '@green-ecolution/backend-client'

vi.mock('@green-ecolution/module-kit/api/backendApi', () => ({
  routingApi: {
    listRoutingStartPoints: vi.fn().mockResolvedValue([]),
  },
}))

import { routingApi } from '@green-ecolution/module-kit/api/backendApi'
import { probeManifest } from '@green-ecolution/module-kit/testing/planningManifest'
import type { ModuleManifest, StopPickerProps } from '@green-ecolution/module-kit/modules/types'

vi.mock('@green-ecolution/module-kit/modules/registry', async () => ({
  moduleManifests: (
    await import('@green-ecolution/module-kit/testing/probeManifest')
  ).probeCapacityModules(),
}))

const activeManifests = vi.fn((): ModuleManifest[] => [probeManifest('alpha')])
vi.mock('@green-ecolution/module-kit/modules/useActiveModules', () => ({
  useActiveModules: () => ({ manifests: activeManifests(), isActive: () => true }),
}))

function ModuleProbe() {
  const module = useWatch<PlanForm, 'module'>({ name: 'module' })
  return <span data-testid="module">{module}</span>
}

function TankUsedProbe() {
  const tankUsed = useWatch<PlanForm, 'transporterTankUsed'>({
    name: 'transporterTankUsed',
  })
  return <span data-testid="tank-used">{String(tankUsed)}</span>
}

function TestWrapper({
  children,
  defaultValues,
}: {
  children: ReactNode
  defaultValues: PlanForm
}) {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })

  const methods = useForm<PlanForm>({
    defaultValues,
    resolver: planDraftResolver<PlanForm>((key) => key),
    mode: FORM_VALIDATION_MODE,
  })

  return (
    <QueryClientProvider client={queryClient}>
      <FormProvider {...methods}>
        {children}
        <span data-testid="is-dirty">{String(methods.formState.isDirty)}</span>
        <span data-testid="is-valid">{String(methods.formState.isValid)}</span>
        <TankUsedProbe />
        <ModuleProbe />
      </FormProvider>
      <Toaster />
    </QueryClientProvider>
  )
}

const futureDate = new Date()
futureDate.setDate(futureDate.getDate() + 7)

const defaultFormValues: PlanForm = {
  date: futureDate,
  status: PlanStatus.Planned,
  transporterId: '',
  trailerId: undefined,
  transporterTankUsed: true,
  driverIds: [],
  stopIds: [],
  description: '',
  startPointName: '',
  module: 'alpha',
}

const mockTransporters = [
  {
    id: 'vehicle-uuid-1',
    numberPlate: 'HH-AB-1234',
    drivingLicense: DrivingLicense.B,
    type: VehicleType.Transporter,
    status: VehicleStatus.Available,
    availability: VehicleAvailability.Available,
  },
  {
    id: 'vehicle-uuid-2',
    numberPlate: 'HH-XY-5678',
    drivingLicense: DrivingLicense.C,
    type: VehicleType.Transporter,
    status: VehicleStatus.Available,
    availability: VehicleAvailability.Available,
  },
] as unknown as Vehicle[]

const mockTrailers = [
  {
    id: 'vehicle-uuid-10',
    numberPlate: 'HH-TR-0001',
    drivingLicense: DrivingLicense.Be,
    type: VehicleType.Trailer,
    status: VehicleStatus.Available,
    availability: VehicleAvailability.Available,
  },
] as unknown as Vehicle[]

const mockUsers = [
  {
    id: '550e8400-e29b-41d4-a716-446655440000',
    firstName: 'Max',
    lastName: 'Mustermann',
    drivingLicenses: [DrivingLicense.B, DrivingLicense.C],
    planSelectable: true,
  },
  {
    id: '550e8400-e29b-41d4-a716-446655440001',
    firstName: 'Anna',
    lastName: 'Schmidt',
    drivingLicenses: [DrivingLicense.B],
    planSelectable: true,
  },
  {
    id: '550e8400-e29b-41d4-a716-446655440002',
    firstName: 'Bernd',
    lastName: 'Bürokraft',
    drivingLicenses: [DrivingLicense.B],
    planSelectable: false,
  },
] as User[]

const driverOptions = async () => {
  await userEvent.click(screen.getByRole('combobox', { name: /verknüpfte mitarbeitende/i }))
  const listbox = await screen.findByRole('listbox')
  return within(listbox)
    .getAllByRole('option')
    .map((option) => option.textContent ?? '')
}

describe('FormForPlan', () => {
  const mockOnSubmit = vi.fn()
  const mockSaveDraft = vi.fn()

  beforeEach(() => {
    vi.clearAllMocks()
    activeManifests.mockReturnValue([probeManifest('alpha')])
  })

  it('renders all form fields', () => {
    render(
      <TestWrapper defaultValues={defaultFormValues}>
        <FormForPlan
          displayError={false}
          transporters={mockTransporters}
          trailers={mockTrailers}
          users={mockUsers}
          formType="create"
          saveDraft={mockSaveDraft}
          onSubmit={mockOnSubmit}
        />
      </TestWrapper>,
    )

    expect(screen.getByText(/datum des einsatzplans/i)).toBeInTheDocument()
    expect(screen.getByLabelText(/verknüpftes fahrzeug/i)).toBeInTheDocument()
    expect(screen.getByLabelText(/verknüpfter anhänger/i)).toBeInTheDocument()
    expect(screen.getByLabelText(/verknüpfte mitarbeitende/i)).toBeInTheDocument()
    expect(screen.getByLabelText(/kurze beschreibung/i)).toBeInTheDocument()
  })

  it('renders transporter select with options', async () => {
    const user = userEvent.setup()

    render(
      <TestWrapper defaultValues={defaultFormValues}>
        <FormForPlan
          displayError={false}
          transporters={mockTransporters}
          trailers={mockTrailers}
          users={mockUsers}
          formType="create"
          saveDraft={mockSaveDraft}
          onSubmit={mockOnSubmit}
        />
      </TestWrapper>,
    )

    const transporterSelect = screen.getByRole('combobox', { name: /verknüpftes fahrzeug/i })
    await user.click(transporterSelect)

    const listbox = await screen.findByRole('listbox')
    expect(within(listbox).getByText(/HH-AB-1234/)).toBeInTheDocument()
    expect(within(listbox).getByText(/HH-XY-5678/)).toBeInTheDocument()
    expect(within(listbox).queryByText('Kein Fahrzeug')).not.toBeInTheDocument()
  })

  it('renders trailer select with options', async () => {
    const user = userEvent.setup()

    render(
      <TestWrapper defaultValues={defaultFormValues}>
        <FormForPlan
          displayError={false}
          transporters={mockTransporters}
          trailers={mockTrailers}
          users={mockUsers}
          formType="create"
          saveDraft={mockSaveDraft}
          onSubmit={mockOnSubmit}
        />
      </TestWrapper>,
    )

    const trailerSelect = screen.getByRole('combobox', { name: /verknüpfter anhänger/i })
    await user.click(trailerSelect)

    const listbox = await screen.findByRole('listbox')
    expect(within(listbox).getByText('Keinen Anhänger')).toBeInTheDocument()
    expect(within(listbox).getByText(/HH-TR-0001/)).toBeInTheDocument()
  })

  it('renders user select with options', async () => {
    render(
      <TestWrapper defaultValues={defaultFormValues}>
        <FormForPlan
          displayError={false}
          transporters={mockTransporters}
          trailers={mockTrailers}
          users={mockUsers}
          formType="create"
          saveDraft={mockSaveDraft}
          onSubmit={mockOnSubmit}
        />
      </TestWrapper>,
    )

    const options = await driverOptions()

    expect(options.some((opt) => opt.includes('Max Mustermann'))).toBe(true)
    expect(options.some((opt) => opt.includes('Anna Schmidt'))).toBe(true)
  })

  it('offers only employees marked as selectable for watering plans', async () => {
    render(
      <TestWrapper defaultValues={defaultFormValues}>
        <FormForPlan
          displayError={false}
          transporters={mockTransporters}
          trailers={mockTrailers}
          users={mockUsers}
          formType="create"
          saveDraft={mockSaveDraft}
          onSubmit={mockOnSubmit}
        />
      </TestWrapper>,
    )

    const options = await driverOptions()

    expect(options.some((opt) => opt.includes('Max Mustermann'))).toBe(true)
    expect(options.some((opt) => opt.includes('Anna Schmidt'))).toBe(true)
    expect(options.some((opt) => opt.includes('Bernd Bürokraft'))).toBe(false)
  })

  it('keeps a stored driver who is no longer selectable hidden from the picker while still validating their licence', async () => {
    const formValues: PlanForm = {
      ...defaultFormValues,
      transporterId: 'vehicle-uuid-1',
      driverIds: ['550e8400-e29b-41d4-a716-446655440002'],
    }

    render(
      <TestWrapper defaultValues={formValues}>
        <FormForPlan
          displayError={false}
          transporters={mockTransporters}
          trailers={mockTrailers}
          users={mockUsers}
          formType="create"
          saveDraft={mockSaveDraft}
          onSubmit={mockOnSubmit}
        />
      </TestWrapper>,
    )

    const options = await driverOptions()
    expect(options.some((opt) => opt.includes('Bernd Bürokraft'))).toBe(false)

    expect(
      screen.queryByText(/kein ausgewählter mitarbeiter hat alle erforderlichen führerscheine/i),
    ).not.toBeInTheDocument()
  })

  it('renders the stop picker of the plan module without asking for a module', () => {
    renderForm(defaultFormValues)

    expect(screen.getByTestId('stop-picker-alpha')).toBeInTheDocument()
    expect(screen.queryByRole('combobox', { name: /modul/i })).not.toBeInTheDocument()
  })

  it('asks for the module before the other fields when several can plan', async () => {
    const user = userEvent.setup()
    activeManifests.mockReturnValue([
      probeManifest('alpha'),
      probeManifest('beta', { labelKey: 'plan:entity.name' }),
    ])
    renderForm(defaultFormValues)

    const moduleSelect = screen.getByRole('combobox', { name: /modul/i })
    const dateLabel = screen.getByText(/datum des einsatzplans/i)
    expect(
      moduleSelect.compareDocumentPosition(dateLabel) & Node.DOCUMENT_POSITION_FOLLOWING,
    ).toBeTruthy()

    await user.click(moduleSelect)
    await user.click(within(await screen.findByRole('listbox')).getByText('Einsatzplan'))

    await waitFor(() => expect(screen.getByTestId('module')).toHaveTextContent('beta'))
    expect(screen.getByTestId('stop-picker-beta')).toBeInTheDocument()
    expect(screen.queryByTestId('stop-picker-alpha')).not.toBeInTheDocument()
  })

  it('hands the stop validation error to the stop picker', async () => {
    const user = userEvent.setup()
    const StopPicker = ({ error }: StopPickerProps) => <p data-testid="picker-error">{error}</p>
    activeManifests.mockReturnValue([probeManifest('alpha', { StopPicker })])
    renderForm(defaultFormValues)

    await user.click(screen.getByRole('button', { name: /speichern/i }))

    await waitFor(() =>
      expect(screen.getByTestId('picker-error')).toHaveTextContent('plan.stop_ids.empty'),
    )
  })

  it('keeps the module of an existing plan fixed', () => {
    activeManifests.mockReturnValue([
      probeManifest('alpha'),
      probeManifest('beta', { labelKey: 'plan:entity.name' }),
    ])
    render(
      <TestWrapper defaultValues={{ ...defaultFormValues, module: 'beta' }}>
        <FormForPlan
          displayError={false}
          transporters={mockTransporters}
          trailers={mockTrailers}
          users={mockUsers}
          onSubmit={mockOnSubmit}
          formType="update"
          saveDraft={mockSaveDraft}
        />
      </TestWrapper>,
    )

    expect(screen.queryByRole('combobox', { name: /modul/i })).not.toBeInTheDocument()
    expect(screen.getByTestId('stop-picker-beta')).toBeInTheDocument()
  })

  it('shows error message when displayError is true', () => {
    render(
      <TestWrapper defaultValues={defaultFormValues}>
        <FormForPlan
          displayError={true}
          errorMessage="Ein Fehler ist aufgetreten"
          transporters={mockTransporters}
          trailers={mockTrailers}
          users={mockUsers}
          formType="create"
          saveDraft={mockSaveDraft}
          onSubmit={mockOnSubmit}
        />
      </TestWrapper>,
    )

    expect(screen.getByText(/ein fehler ist aufgetreten/i)).toBeInTheDocument()
  })

  // Without this the user is stuck: no message tells them what is wrong, and the
  // only control that would produce one is greyed out.
  it('lets an incomplete form be submitted so its errors become visible', async () => {
    const user = userEvent.setup()

    render(
      <TestWrapper defaultValues={defaultFormValues}>
        <FormForPlan
          displayError={false}
          transporters={mockTransporters}
          trailers={mockTrailers}
          users={mockUsers}
          formType="create"
          saveDraft={mockSaveDraft}
          onSubmit={mockOnSubmit}
        />
      </TestWrapper>,
    )

    const submitButton = screen.getByRole('button', { name: /speichern/i })
    expect(submitButton).not.toBeDisabled()

    await user.click(submitButton)

    expect(await screen.findAllByRole('alert')).not.toHaveLength(0)
    expect(mockOnSubmit).not.toHaveBeenCalled()
  })

  it('allows selecting a transporter', async () => {
    const user = userEvent.setup()

    render(
      <TestWrapper defaultValues={defaultFormValues}>
        <FormForPlan
          displayError={false}
          transporters={mockTransporters}
          trailers={mockTrailers}
          users={mockUsers}
          formType="create"
          saveDraft={mockSaveDraft}
          onSubmit={mockOnSubmit}
        />
      </TestWrapper>,
    )

    const transporterSelect = screen.getByRole('combobox', { name: /verknüpftes fahrzeug/i })
    await user.click(transporterSelect)

    const listbox = await screen.findByRole('listbox')
    await user.click(within(listbox).getByText(/HH-AB-1234/))

    await waitFor(() => {
      expect(screen.getByRole('combobox', { name: /verknüpftes fahrzeug/i })).toHaveTextContent(
        /HH-AB-1234/i,
      )
    })
  })

  it('preselects the default start point, not the first one', async () => {
    vi.mocked(routingApi).listRoutingStartPoints.mockResolvedValue([
      {
        id: 'sp-a',
        name: 'A',
        isDefault: false,
        lat: 0,
        lon: 0,
        replenishes: [],
        organizationId: 'org-1',
      },
      {
        id: 'sp-b',
        name: 'B',
        isDefault: true,
        lat: 0,
        lon: 0,
        replenishes: [],
        organizationId: 'org-1',
      },
    ] as StartPointResponse[])

    render(
      <TestWrapper defaultValues={defaultFormValues}>
        <FormForPlan
          displayError={false}
          transporters={mockTransporters}
          trailers={mockTrailers}
          users={mockUsers}
          formType="create"
          saveDraft={mockSaveDraft}
          onSubmit={mockOnSubmit}
        />
      </TestWrapper>,
    )

    const startPointSelect = await screen.findByRole('combobox', { name: /startpunkt/i })

    await waitFor(() => {
      expect(startPointSelect).toHaveTextContent('B')
    })
    expect(startPointSelect).not.toHaveTextContent('A')
  })

  it('does not count the preselected start point as a user change', async () => {
    const user = userEvent.setup()
    vi.mocked(routingApi).listRoutingStartPoints.mockResolvedValue([
      {
        id: 'sp-b',
        name: 'Betriebshof',
        isDefault: true,
        lat: 0,
        lon: 0,
        replenishes: [],
        organizationId: 'org-1',
      },
    ] as StartPointResponse[])

    render(
      <TestWrapper defaultValues={defaultFormValues}>
        <FormForPlan
          displayError={false}
          transporters={mockTransporters}
          trailers={mockTrailers}
          users={mockUsers}
          formType="create"
          saveDraft={mockSaveDraft}
          onSubmit={mockOnSubmit}
        />
      </TestWrapper>,
    )

    const startPointSelect = await screen.findByRole('combobox', { name: /startpunkt/i })
    await waitFor(() => expect(startPointSelect).toHaveTextContent('Betriebshof'))
    expect(screen.getByTestId('is-dirty')).toHaveTextContent('false')

    // Touching a field and undoing the input must leave the form pristine. It
    // only does so if the preselection moved the default instead of writing a
    // value on top of it.
    const description = screen.getByLabelText(/kurze beschreibung/i)
    await user.type(description, 'x')
    await waitFor(() => expect(screen.getByTestId('is-dirty')).toHaveTextContent('true'))

    await user.clear(description)
    await waitFor(() => expect(screen.getByTestId('is-dirty')).toHaveTextContent('false'))
  })

  it('revalidates the form once the start point is preselected', async () => {
    vi.mocked(routingApi).listRoutingStartPoints.mockResolvedValue([
      {
        id: 'sp-b',
        name: 'Betriebshof',
        isDefault: true,
        lat: 0,
        lon: 0,
        replenishes: [],
        organizationId: 'org-1',
      },
    ] as StartPointResponse[])

    // Everything but the start point is filled in, so validity hinges on it alone.
    const almostValid: PlanForm = {
      ...defaultFormValues,
      transporterId: 'vehicle-uuid-1',
      driverIds: ['550e8400-e29b-41d4-a716-446655440000'],
      stopIds: ['cluster-uuid-1'],
    }

    render(
      <TestWrapper defaultValues={almostValid}>
        <FormForPlan
          displayError={false}
          transporters={mockTransporters}
          trailers={mockTrailers}
          users={mockUsers}
          formType="create"
          saveDraft={mockSaveDraft}
          onSubmit={mockOnSubmit}
        />
      </TestWrapper>,
    )

    await waitFor(() => expect(screen.getByTestId('is-valid')).toHaveTextContent('true'))
    expect(screen.getByRole('button', { name: /speichern/i })).not.toBeDisabled()
  })

  function renderForm(defaultValues: PlanForm) {
    return render(
      <TestWrapper defaultValues={defaultValues}>
        <FormForPlan
          displayError={false}
          transporters={mockTransporters}
          trailers={mockTrailers}
          users={mockUsers}
          formType="create"
          saveDraft={mockSaveDraft}
          onSubmit={mockOnSubmit}
        />
      </TestWrapper>,
    )
  }

  const tankCheckbox = () =>
    screen.queryByRole('checkbox', { name: /flüssigkeitstank des fahrzeugs mitnutzen/i })

  it('offers leaving out the transporter tank only once a trailer is selected', () => {
    renderForm(defaultFormValues)

    expect(tankCheckbox()).not.toBeInTheDocument()
  })

  it('lets the transporter tank be left out when a trailer is selected', async () => {
    const user = userEvent.setup()
    renderForm({ ...defaultFormValues, trailerId: 'vehicle-uuid-10' })

    const checkbox = tankCheckbox()
    expect(checkbox).toBeChecked()

    await user.click(checkbox!)

    expect(checkbox).not.toBeChecked()
    expect(screen.getByTestId('tank-used')).toHaveTextContent('false')
  })

  it('uses the transporter tank again once the trailer is removed', async () => {
    const user = userEvent.setup()
    renderForm({ ...defaultFormValues, trailerId: 'vehicle-uuid-10', transporterTankUsed: false })

    await user.click(screen.getByRole('combobox', { name: /verknüpfter anhänger/i }))
    await user.click(within(await screen.findByRole('listbox')).getByText('Keinen Anhänger'))

    expect(tankCheckbox()).not.toBeInTheDocument()
    expect(screen.getByTestId('tank-used')).toHaveTextContent('true')
  })

  it('words the vehicle option after the capacity kind of the plan module', () => {
    activeManifests.mockReturnValue([probeManifest('alpha', { capacityKind: 'bulk' })])
    renderForm({ ...defaultFormValues, trailerId: 'vehicle-uuid-10' })

    expect(
      screen.getByRole('checkbox', { name: 'Schüttgutraum des Fahrzeugs mitnutzen' }),
    ).toBeInTheDocument()
    expect(
      screen.getByText(/Abwählen, wenn nur der Anhänger Schüttgut mitführt/),
    ).toBeInTheDocument()
  })
})
