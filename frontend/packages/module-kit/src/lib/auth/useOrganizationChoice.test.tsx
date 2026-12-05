import { beforeEach, describe, expect, it, vi } from 'vitest'
import { renderHook, waitFor } from '@testing-library/react'
import { useForm, useFormState } from 'react-hook-form'
import type { OrganizationResponse } from '@green-ecolution/backend-client'

const candidates = vi.fn((): OrganizationResponse[] => [])
const home = vi.fn((): string | undefined => undefined)

vi.mock('./useOrganizationsWithPermission', () => ({
  useOrganizationsWithPermission: () => candidates(),
}))
vi.mock('./scope/effectiveRoles', () => ({
  useHomeOrganizationId: () => home(),
}))

const { useOrganizationChoice } = await import('./useOrganizationChoice')

interface TestForm {
  name?: string
  organizationId?: string
}

const org = (id: string) => ({ id, name: id, memberCount: 0 }) as OrganizationResponse

const renderChoice = (defaultValues: TestForm = {}) =>
  renderHook(() => {
    const form = useForm<TestForm>({ defaultValues })
    const { isDirty } = useFormState({ control: form.control })
    const organizations = useOrganizationChoice(form, 'sensor:create')
    return { form, isDirty, organizations }
  })

describe('useOrganizationChoice', () => {
  beforeEach(() => {
    candidates.mockReturnValue([])
    home.mockReturnValue(undefined)
  })

  it('preselects the home organization without making the form dirty', async () => {
    candidates.mockReturnValue([org('a'), org('home')])
    home.mockReturnValue('home')
    const { result } = renderChoice()
    await waitFor(() => expect(result.current.form.getValues('organizationId')).toBe('home'))
    expect(result.current.isDirty).toBe(false)
    expect(result.current.organizations.map((o) => o.id)).toEqual(['a', 'home'])
  })

  it('falls back to the first candidate when home is not among them', async () => {
    candidates.mockReturnValue([org('a'), org('b')])
    home.mockReturnValue('home')
    const { result } = renderChoice()
    await waitFor(() => expect(result.current.form.getValues('organizationId')).toBe('a'))
  })

  it('sets the value for a single candidate', async () => {
    candidates.mockReturnValue([org('only')])
    const { result } = renderChoice()
    await waitFor(() => expect(result.current.form.getValues('organizationId')).toBe('only'))
    expect(result.current.isDirty).toBe(false)
  })

  it('keeps a value that is already set', async () => {
    candidates.mockReturnValue([org('a'), org('home')])
    home.mockReturnValue('home')
    const { result } = renderChoice({ organizationId: 'a' })
    await new Promise((resolve) => setTimeout(resolve, 20))
    expect(result.current.form.getValues('organizationId')).toBe('a')
  })

  it('selects nothing without candidates', async () => {
    const { result } = renderChoice()
    await new Promise((resolve) => setTimeout(resolve, 20))
    expect(result.current.form.getValues('organizationId')).toBeUndefined()
  })
})
