import type { ReactNode } from 'react'
import { beforeEach, describe, expect, it, vi, type MockInstance } from 'vitest'
import { act, screen, waitFor } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { FormProvider, useFormState, useWatch } from 'react-hook-form'
import type { OrganizationResponse, UserResponse } from '@green-ecolution/backend-client'
import type { WasteBinForm } from '../lib/drafts'
import { organizationApi, userApi } from '@green-ecolution/module-kit/api/backendApi'
import type { MapClickLngLat } from '@green-ecolution/module-kit/components/map-gl/useMapClick'
import type { Permissions } from '@green-ecolution/module-kit/lib/auth/permissions'
import useFormDraftStore from '@green-ecolution/module-kit/store/form/formDraftStore'
import { wasteBinApi } from '../api/client'
import { wasteBinFixtures } from '../testing/bins'
import { renderInRouter } from '@green-ecolution/module-kit/testing/router'

const mapClick: { current?: (pos: MapClickLngLat) => void } = {}

vi.mock('@green-ecolution/module-kit/components/map-gl/MapPreview', () => ({
  default: ({ children }: { children?: ReactNode }) => <div>{children}</div>,
}))
vi.mock('@green-ecolution/module-kit/components/map-gl/useMapClick', () => ({
  useMapClick: (onClick: (pos: MapClickLngLat) => void) => {
    mapClick.current = onClick
  },
}))
vi.mock('@green-ecolution/module-kit/components/map-gl/DraggableMarker', () => ({
  default: ({ onDragEnd }: { onDragEnd?: (pos: { lat: number; lng: number }) => void }) => (
    <button type="button" onClick={() => onDragEnd?.({ lat: 54.79, lng: 9.44 })}>
      Marker verschieben
    </button>
  ),
}))

const permissions = vi.fn((): Permissions => new Set<string>())
vi.mock('@green-ecolution/module-kit/lib/auth/usePermissions', () => ({
  usePermissions: () => permissions(),
}))

vi.mock('@green-ecolution/module-kit/lib/auth/authSessionContext', () => ({
  useAuthSession: () => ({ isAuthenticated: true }),
}))

const { default: FormForWasteBin } = await import('./FormForWasteBin')
const { NEW_WASTE_BIN_DEFAULTS, useWasteBinForm } = await import('../hooks/useWasteBinForm')
const { useOrganizationChoice } =
  await import('@green-ecolution/module-kit/lib/auth/useOrganizationChoice')

const org = (id: string, name: string, parentId?: string) =>
  ({ id, name, parentId, memberCount: 0 }) as OrganizationResponse

const me = {
  id: 'user-1',
  organization: org('org-1', 'Stadt Flensburg'),
  roles: [{ id: 'role-1', organizationId: 'org-1', permissions: ['waste_bin:create'] }],
} as unknown as UserResponse

function DirtyProbe() {
  const { isDirty } = useFormState()
  const organizationId = useWatch<WasteBinForm, 'organizationId'>({ name: 'organizationId' })
  return (
    <output data-testid="dirty" data-organization={organizationId ?? ''}>
      {String(isDirty)}
    </output>
  )
}

function CreateHarness() {
  const { form, mutate, isError, error } = useWasteBinForm('create', {
    initForm: NEW_WASTE_BIN_DEFAULTS,
  })
  const organizations = useOrganizationChoice(form, 'waste_bin:create')
  return (
    <FormProvider {...form}>
      <FormForWasteBin
        organizations={organizations}
        displayError={isError}
        errorMessage={error?.message}
        onSubmit={(data) => mutate(data)}
      />
      <DirtyProbe />
    </FormProvider>
  )
}

const fillMasterData = async (
  user: ReturnType<typeof userEvent.setup>,
  { depth = '120' }: { depth?: string } = {},
) => {
  await user.type(await screen.findByLabelText(/Behälternummer/), 'B-0100')
  await user.type(screen.getByLabelText(/Volumen/), '1100')
  await user.type(screen.getByLabelText(/Tiefe/), depth)
}

describe('FormForWasteBin', { timeout: 20_000 }, () => {
  let listOrganizations: MockInstance<typeof organizationApi.listOrganizations>

  beforeEach(() => {
    vi.restoreAllMocks()
    useFormDraftStore.getState().clearAllFormDrafts()
    mapClick.current = undefined
    permissions.mockReturnValue(new Set(['waste_bin:create', 'organization:read']))
    vi.spyOn(userApi, 'getMe').mockResolvedValue(me)
    listOrganizations = vi
      .spyOn(organizationApi, 'listOrganizations')
      .mockResolvedValue([org('org-root', 'Wurzel'), org('org-1', 'Stadt Flensburg', 'org-root')])
  })

  // A dirty untouched form makes leaving it ask "Seite verlassen?".
  it('stays clean after the own organization is preselected and a field is typed and cleared', async () => {
    const user = userEvent.setup()
    renderInRouter(<CreateHarness />)

    await waitFor(() =>
      expect(screen.getByTestId('dirty')).toHaveAttribute('data-organization', 'org-1'),
    )
    const number = await screen.findByLabelText(/Behälternummer/)
    await user.type(number, 'B')
    await user.clear(number)

    expect(screen.getByTestId('dirty')).toHaveTextContent('false')
  })

  it('reports every required field and sends nothing', async () => {
    const create = vi.spyOn(wasteBinApi, 'createWasteBin')
    const user = userEvent.setup()
    renderInRouter(<CreateHarness />)

    await user.click(await screen.findByRole('button', { name: /Speichern/ }))

    expect(await screen.findByText('Behälternummer ist erforderlich.')).toBeInTheDocument()
    expect(screen.getByText('Das Volumen muss eine Zahl sein.')).toBeInTheDocument()
    expect(screen.getByText('Die Tiefe muss eine ganze Zahl sein.')).toBeInTheDocument()
    expect(screen.getByText('Bitte den Standort auf der Karte wählen.')).toBeInTheDocument()
    expect(create).not.toHaveBeenCalled()
  })

  it('shows the domain message for a depth of 0', async () => {
    const user = userEvent.setup()
    renderInRouter(<CreateHarness />)

    await fillMasterData(user, { depth: '0' })
    await user.click(screen.getByRole('button', { name: /Speichern/ }))

    expect(await screen.findByText('Tiefe muss zwischen 1 und 1000 cm liegen.')).toBeInTheDocument()
  })

  it('creates the bin at the marker position in the own organization', async () => {
    const create = vi
      .spyOn(wasteBinApi, 'createWasteBin')
      .mockResolvedValue({ ...wasteBinFixtures[1], id: 'new-bin' })
    const user = userEvent.setup()
    renderInRouter(<CreateHarness />)

    await fillMasterData(user)
    act(() => mapClick.current?.({ lat: 54.78, lng: 9.43 }))
    await user.click(await screen.findByRole('button', { name: 'Marker verschieben' }))
    await user.click(screen.getByRole('button', { name: /Speichern/ }))

    await waitFor(() =>
      expect(create).toHaveBeenCalledWith({
        wasteBinCreateRequest: {
          number: 'B-0100',
          latitude: 54.79,
          longitude: 9.44,
          volumeLiters: 1100,
          depthCm: 120,
          organizationId: 'org-1',
        },
      }),
    )
  })

  it('offers the organization only when there is a choice', async () => {
    renderInRouter(<CreateHarness />)
    await screen.findByLabelText(/Behälternummer/)
    await waitFor(() => expect(listOrganizations).toHaveBeenCalled())
    // The role grants org-1 only; a subtree of one leaves nothing to pick.
    expect(screen.queryByText('Organisation')).not.toBeInTheDocument()
  })
})
