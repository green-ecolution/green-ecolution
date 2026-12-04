import { useState } from 'react'
import { beforeEach, describe, it, expect, vi } from 'vitest'
import { render, screen, userEvent } from '@green-ecolution/module-kit/testing/utils'
import { UNRESTRICTED, type Permissions } from '@green-ecolution/module-kit/lib/auth/permissions'

const state = vi.hoisted(
  (): {
    orgId: string
    pathname: string
    permsByOrg: Partial<Record<string, Permissions>> | undefined
    loadError: Error | null
  } => ({
    orgId: 'amt',
    pathname: '/settings/organization/amt/roles',
    permsByOrg: undefined,
    loadError: null,
  }),
)

vi.mock('@tanstack/react-router', () => {
  const Counter = () => {
    const [count, setCount] = useState(0)
    return <button onClick={() => setCount(count + 1)}>clicks {count}</button>
  }
  return {
    getRouteApi: () => ({ useParams: () => ({ orgId: state.orgId }) }),
    useLocation: () => ({ pathname: state.pathname }),
    Outlet: Counter,
  }
})
vi.mock('@/lib/auth/usePermissionsIn', () => ({
  usePermissionsLoadError: () => state.loadError,
  usePermissionsResolver: () =>
    state.permsByOrg &&
    ((orgId: string | null) =>
      (orgId === null ? undefined : state.permsByOrg?.[orgId]) ?? new Set<string>()),
}))
vi.mock('@green-ecolution/module-kit/components/layout/Forbidden', () => ({
  default: () => <p>forbidden</p>,
}))

const { default: SettingsOrganizationOutlet } = await import('./SettingsOrganizationOutlet')

describe('SettingsOrganizationOutlet', () => {
  beforeEach(() => {
    state.orgId = 'amt'
    state.pathname = '/settings/organization/amt/roles'
    state.permsByOrg = { amt: UNRESTRICTED, nord: UNRESTRICTED }
    state.loadError = null
  })

  it('keeps the page state while the organization stays the same', async () => {
    const { rerender } = render(<SettingsOrganizationOutlet />)
    await userEvent.click(screen.getByRole('button'))

    rerender(<SettingsOrganizationOutlet />)

    expect(screen.getByRole('button')).toHaveTextContent('clicks 1')
  })

  it('remounts the page when the organization changes', async () => {
    const { rerender } = render(<SettingsOrganizationOutlet />)
    await userEvent.click(screen.getByRole('button'))

    state.orgId = 'nord'
    rerender(<SettingsOrganizationOutlet />)

    expect(screen.getByRole('button')).toHaveTextContent('clicks 0')
  })

  it('renders the page with the right in the selected organization', () => {
    state.permsByOrg = { amt: new Set(['role:read']) }
    render(<SettingsOrganizationOutlet />)
    expect(screen.getByRole('button')).toBeInTheDocument()
  })

  it('is forbidden without the right in the selected organization', () => {
    state.permsByOrg = { amt: new Set(['organization:read']), nord: new Set(['role:read']) }
    render(<SettingsOrganizationOutlet />)
    expect(screen.getByText('forbidden')).toBeInTheDocument()
    expect(screen.queryByRole('button')).not.toBeInTheDocument()
  })

  it('requires organization:read for the overview', () => {
    state.pathname = '/settings/organization/amt'
    state.permsByOrg = { amt: new Set(['start_point:read']) }
    render(<SettingsOrganizationOutlet />)
    expect(screen.getByText('forbidden')).toBeInTheDocument()
  })

  it('checks a detail page against its list', () => {
    state.pathname = '/settings/organization/amt/plugins/kataster'
    state.permsByOrg = { amt: new Set(['role:read']) }
    render(<SettingsOrganizationOutlet />)
    expect(screen.getByText('forbidden')).toBeInTheDocument()
  })

  it('renders nothing while the rights load', () => {
    state.permsByOrg = undefined
    render(<SettingsOrganizationOutlet />)
    expect(screen.queryByRole('button')).not.toBeInTheDocument()
    expect(screen.queryByText('forbidden')).not.toBeInTheDocument()
  })

  it('surfaces a failed request for the rights instead of staying blank', () => {
    vi.spyOn(console, 'error').mockImplementation(() => undefined)
    state.permsByOrg = undefined
    state.loadError = new Error('GET /users/me failed')
    expect(() => render(<SettingsOrganizationOutlet />)).toThrow('GET /users/me failed')
  })
})
