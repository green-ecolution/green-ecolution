import { describe, it, expect, vi, beforeEach } from 'vitest'
import { render, screen, waitFor } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import FormForTree from './FormForTree'
import { TreeForm } from '../../schema/treeSchema'
import { FormProvider, useForm } from 'react-hook-form'
import { treesPlantingYearMax, treesPlantingYearMin } from '@green-ecolution/domain-wasm'
import { treeDraftResolver } from '../../lib/drafts'
import { ReactNode } from 'react'
import { FORM_VALIDATION_MODE } from '@green-ecolution/module-kit/hooks/form/useEntityForm'
import { useIssueTranslator } from '@green-ecolution/module-kit/lib/i18n/validation'
import { TREES } from '../../lib/targets'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { Toaster } from '@green-ecolution/ui'

function TestWrapper({
  children,
  defaultValues,
}: {
  children: ReactNode
  defaultValues: TreeForm
}) {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })

  const translate = useIssueTranslator(TREES)

  // Mirrors the production wiring in useEntityForm; a divergent mode here would
  // hide exactly the bugs these tests exist to catch.
  const methods = useForm<TreeForm>({
    defaultValues,
    // The real translator, like useTreeForm uses: a stub returning the key
    // would hide whether the catalog actually resolves and interpolates.
    resolver: treeDraftResolver<TreeForm>(translate),
    mode: FORM_VALIDATION_MODE,
  })

  return (
    <QueryClientProvider client={queryClient}>
      <FormProvider {...methods}>{children}</FormProvider>
      <Toaster />
    </QueryClientProvider>
  )
}

const defaultFormValues: TreeForm = {
  latitude: 53.5511,
  longitude: 9.9937,
  number: '',
  species: '',
  plantingYear: 2024,
  description: '',
}

describe('FormForTree', () => {
  const mockOnSubmit = vi.fn()
  const mockOnChangeLocation = vi.fn()

  const renderForm = (
    values: TreeForm = defaultFormValues,
    props: Partial<Parameters<typeof FormForTree>[0]> = {},
  ) =>
    render(
      <TestWrapper defaultValues={values}>
        <FormForTree
          isReadonly={false}
          displayError={false}
          onChangeLocation={mockOnChangeLocation}
          onSubmit={mockOnSubmit}
          {...props}
        />
      </TestWrapper>,
    )

  beforeEach(() => {
    vi.clearAllMocks()
  })

  it('renders all form fields when not readonly, the required ones marked', () => {
    renderForm()

    expect(screen.getByLabelText(/baumnummer/i)).toBeRequired()
    expect(screen.getByLabelText(/baumart/i)).toBeRequired()
    expect(screen.getByLabelText(/pflanzjahr/i)).toBeRequired()
    expect(screen.getByLabelText(/kurze beschreibung/i)).toBeInTheDocument()
  })

  it('the_form_has_no_cluster_field', () => {
    renderForm()

    expect(screen.queryByLabelText(/bewässerungsgruppe/i)).not.toBeInTheDocument()
    expect(screen.queryByRole('combobox')).not.toBeInTheDocument()
  })

  it('hides editable fields when readonly is true', () => {
    renderForm(defaultFormValues, { isReadonly: true })

    expect(screen.queryByLabelText(/baumnummer/i)).not.toBeInTheDocument()
    expect(screen.queryByLabelText(/baumart/i)).not.toBeInTheDocument()
    expect(screen.queryByLabelText(/pflanzjahr/i)).not.toBeInTheDocument()
    expect(screen.getByLabelText(/kurze beschreibung/i)).toBeInTheDocument()
  })

  it('displays coordinates', () => {
    renderForm()

    expect(screen.getByText(/53\.5511/)).toBeInTheDocument()
    expect(screen.getByText(/9\.9937/)).toBeInTheDocument()
  })

  it('calls onChangeLocation when location button is clicked', async () => {
    const user = userEvent.setup()
    renderForm()

    await user.click(screen.getByRole('button', { name: /standort des baumes anpassen/i }))

    expect(mockOnChangeLocation).toHaveBeenCalled()
  })

  it('shows error message when displayError is true', () => {
    renderForm(defaultFormValues, {
      displayError: true,
      errorMessage: 'Ein Fehler ist aufgetreten',
    })

    expect(screen.getByText(/ein fehler ist aufgetreten/i)).toBeInTheDocument()
  })

  it('submits a valid form', async () => {
    const user = userEvent.setup()
    renderForm({ ...defaultFormValues, number: 'T-001', species: 'Oak' })

    await user.click(screen.getByRole('button', { name: /speichern/i }))

    await waitFor(() => expect(mockOnSubmit).toHaveBeenCalled())
  })

  it('expands a shorthand planting year when the field is left (#61)', async () => {
    const user = userEvent.setup()
    renderForm()

    const plantingYear = screen.getByLabelText(/pflanzjahr/i)
    await user.clear(plantingYear)
    await user.type(plantingYear, '25')
    await user.tab()

    await waitFor(() => expect(plantingYear).toHaveValue(2025))
  })

  // Without bounds the spinner arrows walk straight past what the domain accepts.
  it('constrains the planting year stepper to the supported range', () => {
    renderForm()

    const plantingYear = screen.getByLabelText(/pflanzjahr/i)
    expect(plantingYear).toHaveAttribute('min', String(treesPlantingYearMin()))
    expect(plantingYear).toHaveAttribute('max', String(treesPlantingYearMax()))
  })

  // A future year is valid input (a planned planting), so this is a hint and
  // not one of the red validation errors.
  it('points out a planting year that lies in the future', async () => {
    const user = userEvent.setup()
    renderForm()

    const plantingYear = screen.getByLabelText(/pflanzjahr/i)
    await user.clear(plantingYear)
    await user.type(plantingYear, String(new Date().getFullYear() + 3))

    expect(await screen.findByText(/liegt in der zukunft/i)).toBeInTheDocument()
  })

  it('keeps quiet about the future for a planting year that has passed', async () => {
    const user = userEvent.setup()
    renderForm()

    const plantingYear = screen.getByLabelText(/pflanzjahr/i)
    await user.clear(plantingYear)
    await user.type(plantingYear, '2020')

    expect(screen.queryByText(/liegt in der zukunft/i)).not.toBeInTheDocument()
  })

  it('shows the validation message for an out-of-range planting year', async () => {
    const user = userEvent.setup()
    renderForm()

    const plantingYear = screen.getByLabelText(/pflanzjahr/i)
    await user.clear(plantingYear)
    await user.type(plantingYear, '202')
    await user.tab()

    const alert = await screen.findByRole('alert')
    expect(alert).toHaveTextContent(String(treesPlantingYearMin()))
    expect(alert).toHaveTextContent(String(treesPlantingYearMax()))
    expect(alert.textContent).not.toContain('{')
  })

  // Without this the user is stuck: no message tells them what is wrong, and the
  // only control that would produce one is greyed out.
  it('lets an incomplete form be submitted so its errors become visible', async () => {
    const user = userEvent.setup()
    renderForm()

    const submitButton = screen.getByRole('button', { name: /speichern/i })
    expect(submitButton).not.toBeDisabled()

    await user.click(submitButton)

    expect(await screen.findAllByRole('alert')).not.toHaveLength(0)
    expect(screen.getByText('Art ist erforderlich.')).toBeInTheDocument()
    expect(mockOnSubmit).not.toHaveBeenCalled()
  })

  it('still reports blur to the form while expanding the planting year', async () => {
    const user = userEvent.setup()
    const onBlur = vi.fn()
    renderForm(defaultFormValues, { onBlur })

    const plantingYear = screen.getByLabelText(/pflanzjahr/i)
    await user.clear(plantingYear)
    await user.type(plantingYear, '25')
    await user.tab()

    await waitFor(() => expect(onBlur).toHaveBeenCalled())
  })
})
