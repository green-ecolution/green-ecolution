import { describe, expect, it, vi } from 'vitest'
import { render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { FormProvider, useForm, useWatch } from 'react-hook-form'
import type { OrganizationResponse } from '@green-ecolution/backend-client'
import OrganizationField from './OrganizationField'

const org = (id: string, name: string) => ({ id, name, memberCount: 0 }) as OrganizationResponse
const two = [org('a', 'Alpha'), org('b', 'Beta')]

function Harness({
  organizations,
  onChange,
  children,
}: {
  organizations: OrganizationResponse[]
  onChange?: (id: string) => void
  children?: React.ReactNode
}) {
  const form = useForm<{ organizationId?: string }>({ defaultValues: { organizationId: 'a' } })
  const value = useWatch({ control: form.control, name: 'organizationId' })
  return (
    <FormProvider {...form}>
      <OrganizationField organizations={organizations} hint="Hinweis" onChange={onChange}>
        {children}
      </OrganizationField>
      <output data-testid="value">{value}</output>
    </FormProvider>
  )
}

describe('OrganizationField', () => {
  it('renders nothing below two organizations', () => {
    const { container } = render(<Harness organizations={[org('a', 'Alpha')]} />)
    expect(screen.queryByText('Hinweis')).not.toBeInTheDocument()
    expect(container.querySelector('#organizationId')).toBeNull()
  })

  it('renders the labelled combobox and the hint for two organizations', () => {
    render(<Harness organizations={two} />)
    expect(screen.getByRole('combobox', { name: /Organisation/ })).toBeInTheDocument()
    expect(screen.getByText('Hinweis')).toBeInTheDocument()
  })

  it('renders children below the hint', () => {
    render(
      <Harness organizations={two}>
        <p>Bäume entfernt</p>
      </Harness>,
    )
    const hint = screen.getByText('Hinweis')
    const extra = screen.getByText('Bäume entfernt')
    expect(hint.compareDocumentPosition(extra) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()
  })

  it('lets onChange replace the field handler', async () => {
    const onChange = vi.fn()
    const user = userEvent.setup()
    render(<Harness organizations={two} onChange={onChange} />)
    await user.click(screen.getByRole('combobox', { name: /Organisation/ }))
    await user.click(await screen.findByText('Beta'))
    expect(onChange).toHaveBeenCalledWith('b')
    expect(screen.getByTestId('value')).toHaveTextContent('a')
  })
})
