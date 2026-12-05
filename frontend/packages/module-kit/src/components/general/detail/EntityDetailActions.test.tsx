import { beforeEach, describe, expect, it, vi } from 'vitest'
import { render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import type { ComponentProps } from 'react'
import type { Permissions } from '../../../lib/auth/permissions'
import EntityDetailActions from './EntityDetailActions'

const calls: string[] = []
const permissions = vi.fn((): Permissions => new Set<string>())
const navigate = vi.fn((options: unknown) => {
  calls.push(`navigate:${JSON.stringify(options)}`)
  return Promise.resolve()
})
const invalidate = vi.fn((_roots: unknown, options?: unknown) => {
  calls.push(options ? 'invalidate:reload' : 'invalidate')
  return Promise.resolve()
})
const toast = vi.fn((message: string, type?: string) => {
  calls.push(`toast:${type ?? 'success'}:${message}`)
})
const targets = vi.fn(() => [
  { id: 'org-2', name: 'TBZ', memberCount: 0 },
  { id: 'org-3', name: 'Extern', memberCount: 0 },
])

vi.mock('@tanstack/react-router', () => ({
  Link: ({ children, to }: { children: React.ReactNode; to: string }) => (
    <a href={to}>{children}</a>
  ),
  useNavigate: () => navigate,
}))
vi.mock('../../../lib/auth/usePermissions', () => ({ usePermissions: () => permissions() }))
vi.mock('../transfer/useTransferTargets', () => ({ useTransferTargets: () => targets() }))
vi.mock('../../../lib/queryInvalidation', () => ({ useInvalidateQueryRoots: () => invalidate }))
vi.mock('../../../hooks/createToast', () => ({ default: () => toast }))

const roots = [['things']] as const

const transferProps = (
  over: Partial<NonNullable<ComponentProps<typeof EntityDetailActions>['transfer']>> = {},
) => ({
  permission: 'sensor:update' as const,
  organizationId: 'org-1',
  run: vi.fn().mockResolvedValue(undefined),
  invalidates: roots,
  texts: {
    dialogTitle: 'Verschieben?',
    dialogDescription: 'Zieht um.',
    success: 'Verschoben',
    error: 'Verschieben fehlgeschlagen',
  },
  ...over,
})

const removeProps = (run = vi.fn().mockResolvedValue(undefined)) => ({
  permission: 'sensor:delete' as const,
  run,
  leaveTo: { to: '/dashboard' } as const,
  invalidates: roots,
  texts: {
    menuItem: 'Ding löschen',
    dialogTitle: 'Ding löschen?',
    dialogDescription: 'Weg ist weg.',
    success: 'Gelöscht',
    error: 'Löschen fehlgeschlagen',
  },
})

const openMenu = async (user: ReturnType<typeof userEvent.setup>) =>
  user.click(await screen.findByRole('button', { name: 'Weitere Aktionen' }))

describe('EntityDetailActions', { timeout: 20_000 }, () => {
  beforeEach(() => {
    calls.length = 0
    vi.clearAllMocks()
    permissions.mockReturnValue(new Set())
  })

  it('renders nothing without any permission', () => {
    const { container } = render(
      <EntityDetailActions
        edit={{ link: { to: '/info' }, label: 'Bearbeiten', permission: 'sensor:update' }}
        transfer={transferProps()}
        remove={removeProps()}
      />,
    )
    expect(container).toBeEmptyDOMElement()
  })

  it('offers the edit link with the update right', () => {
    permissions.mockReturnValue(new Set(['sensor:update']))
    render(
      <EntityDetailActions
        edit={{ link: { to: '/info' }, label: 'Bearbeiten', permission: 'sensor:update' }}
      />,
    )
    expect(screen.getByRole('link', { name: /Bearbeiten/ })).toHaveAttribute('href', '/info')
    expect(screen.queryByRole('button', { name: 'Weitere Aktionen' })).not.toBeInTheDocument()
  })

  it('transfers to the chosen organization, then toasts and reloads', async () => {
    permissions.mockReturnValue(new Set(['sensor:update']))
    const props = transferProps()
    const user = userEvent.setup()
    render(<EntityDetailActions transfer={props} />)

    await openMenu(user)
    await user.click(
      await screen.findByRole('menuitem', { name: 'In andere Organisation verschieben' }),
    )
    await user.click(screen.getByRole('combobox', { name: /zielorganisation/i }))
    await user.click(screen.getByRole('option', { name: 'TBZ' }))
    await user.click(screen.getByRole('button', { name: 'Verschieben' }))

    await waitFor(() => expect(props.run).toHaveBeenCalledWith('org-2'))
    await waitFor(() => expect(invalidate).toHaveBeenCalledWith(roots, { reloadRoutes: true }))
    expect(toast).toHaveBeenCalledWith('Verschoben')
  })

  it('shows the error toast when the transfer fails', async () => {
    permissions.mockReturnValue(new Set(['sensor:update']))
    const props = transferProps({ run: vi.fn().mockRejectedValue(new Error('no')) })
    const user = userEvent.setup()
    render(<EntityDetailActions transfer={props} />)

    await openMenu(user)
    await user.click(
      await screen.findByRole('menuitem', { name: 'In andere Organisation verschieben' }),
    )
    await user.click(screen.getByRole('combobox', { name: /zielorganisation/i }))
    await user.click(screen.getByRole('option', { name: 'TBZ' }))
    await user.click(screen.getByRole('button', { name: 'Verschieben' }))

    await waitFor(() => expect(toast).toHaveBeenCalledWith('Verschieben fehlgeschlagen', 'error'))
    expect(invalidate).not.toHaveBeenCalled()
  })

  it('disables a blocked transfer and shows the reason', async () => {
    permissions.mockReturnValue(new Set(['sensor:update']))
    const user = userEvent.setup()
    render(
      <EntityDetailActions transfer={transferProps({ blockedReason: 'Gehört zu Gruppe A' })} />,
    )

    await openMenu(user)
    const item = await screen.findByRole('menuitem', { name: /In andere Organisation/ })
    expect(item).toHaveAttribute('aria-disabled', 'true')
    expect(within(item).getByText('Gehört zu Gruppe A')).toBeInTheDocument()
  })

  it('offers no transfer without targets', () => {
    permissions.mockReturnValue(new Set(['sensor:update']))
    targets.mockReturnValueOnce([])
    render(<EntityDetailActions transfer={transferProps()} />)
    expect(screen.queryByRole('button', { name: 'Weitere Aktionen' })).not.toBeInTheDocument()
  })

  it('deletes, then navigates, then invalidates, then toasts', async () => {
    permissions.mockReturnValue(new Set(['sensor:delete']))
    const run = vi.fn().mockImplementation(() => {
      calls.push('run')
      return Promise.resolve()
    })
    const user = userEvent.setup()
    render(<EntityDetailActions remove={removeProps(run)} />)

    await openMenu(user)
    await user.click(await screen.findByRole('menuitem', { name: /Ding löschen/ }))
    const dialog = await screen.findByRole('alertdialog')
    expect(within(dialog).getByText('Ding löschen?')).toBeInTheDocument()
    expect(run).not.toHaveBeenCalled()
    await user.click(within(dialog).getByRole('button', { name: /Löschen/ }))

    await waitFor(() => expect(calls).toHaveLength(4))
    expect(calls).toEqual([
      'run',
      'navigate:{"to":"/dashboard"}',
      'invalidate',
      'toast:success:Gelöscht',
    ])
  })

  it('shows the error toast and stays when the delete fails', async () => {
    permissions.mockReturnValue(new Set(['sensor:delete']))
    vi.spyOn(console, 'error').mockImplementation(() => undefined)
    const user = userEvent.setup()
    render(<EntityDetailActions remove={removeProps(vi.fn().mockRejectedValue(new Error('no')))} />)

    await openMenu(user)
    await user.click(await screen.findByRole('menuitem', { name: /Ding löschen/ }))
    await user.click(
      within(await screen.findByRole('alertdialog')).getByRole('button', { name: /Löschen/ }),
    )

    await waitFor(() => expect(toast).toHaveBeenCalledWith('Löschen fehlgeschlagen', 'error'))
    expect(navigate).not.toHaveBeenCalled()
    expect(invalidate).not.toHaveBeenCalled()
  })

  it('renders extra items before transfer and delete', async () => {
    permissions.mockReturnValue(new Set(['sensor:update', 'sensor:delete']))
    const { DropdownMenuItem } = await import('@green-ecolution/ui')
    const user = userEvent.setup()
    render(
      <EntityDetailActions
        transfer={transferProps()}
        remove={removeProps()}
        extraItems={<DropdownMenuItem>Zusatz</DropdownMenuItem>}
      />,
    )

    await openMenu(user)
    const names = (await screen.findAllByRole('menuitem')).map((item) => item.textContent)
    expect(names[0]).toBe('Zusatz')
    expect(names[1]).toMatch(/verschieben/)
    expect(names[2]).toMatch(/Ding löschen/)
  })
})
