import { beforeEach, describe, expect, it, vi } from 'vitest'
import { screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import type { CommentSubject } from '@green-ecolution/module-kit/api/queries'
import type { Permissions } from '@green-ecolution/module-kit/lib/auth/permissions'
import { renderInRouter } from '@green-ecolution/module-kit/testing/router'
import { BIN_FIRST_ID, binFixtures } from '../testing/bins'
import { binApi } from '../api/client'

vi.stubEnv('VITE_AUTH_BYPASS', 'true')

const permissions = vi.fn((): Permissions => new Set<string>())
vi.mock('@green-ecolution/module-kit/lib/auth/usePermissions', () => ({
  usePermissions: () => permissions(),
}))

const getMe = vi.fn()
const listOrganizations = vi.fn()
vi.mock('@green-ecolution/module-kit/api/backendApi', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@green-ecolution/module-kit/api/backendApi')>()),
  userApi: { getMe: () => getMe() as unknown, listMyOrganizations: () => [] },
  organizationApi: { listOrganizations: () => listOrganizations() as unknown },
}))

vi.mock('@green-ecolution/module-kit/lib/auth/authSessionContext', () => ({
  useAuthSession: () => ({ isAuthenticated: true, accessToken: null }),
}))

// The core section is tested on its own; here only the subject it gets matters.
vi.mock('@green-ecolution/module-kit/components/comments/CommentsSection', () => ({
  default: ({ subject }: { subject: CommentSubject }) => (
    <section aria-label="Kommentare">
      {subject.kind === 'target'
        ? `${subject.target.module}/${subject.target.kind}/${subject.target.id}`
        : subject.id}
    </section>
  ),
}))

const { default: BinDetail } = await import('./BinDetail')

const [fullBin, normalBin] = binFixtures

describe('BinDetail', { timeout: 20_000 }, () => {
  beforeEach(() => {
    vi.restoreAllMocks()
    permissions.mockReturnValue(new Set(['waste_bin:read']))
  })

  it('shows master data and no fill section without a task', async () => {
    renderInRouter(<BinDetail bin={fullBin} />)

    const masterData = await screen.findByRole('region', { name: 'Stammdaten' })
    expect(within(masterData).getByText('1100 l')).toBeInTheDocument()
    expect(within(masterData).getByText('120 cm')).toBeInTheDocument()
    expect(within(masterData).getByText(/27\.10\.2026/)).toBeInTheDocument()
    expect(screen.queryByRole('region', { name: 'Füllstand' })).not.toBeInTheDocument()
  })

  it('links the attached sensor', async () => {
    renderInRouter(<BinDetail bin={fullBin} />)
    const link = await screen.findByRole('link', { name: /eui-a84041000181c2f1/ })
    expect(link).toHaveAttribute('href', '/sensors/eui-a84041000181c2f1')
  })

  it('says so when no sensor is attached', async () => {
    renderInRouter(<BinDetail bin={normalBin} />)
    const masterData = await screen.findByRole('region', { name: 'Stammdaten' })
    expect(within(masterData).getByText('Kein Sensor verbunden')).toBeInTheDocument()
  })

  it('shows the comments of the bin target', async () => {
    renderInRouter(<BinDetail bin={fullBin} />)
    expect(await screen.findByRole('region', { name: 'Kommentare' })).toHaveTextContent(
      `bins/bin/${BIN_FIRST_ID}`,
    )
  })

  it('hides edit and delete without the rights', async () => {
    renderInRouter(<BinDetail bin={fullBin} />)
    await screen.findByRole('region', { name: 'Stammdaten' })
    expect(screen.queryByRole('link', { name: /Behälter bearbeiten/ })).not.toBeInTheDocument()
    expect(screen.queryByRole('button', { name: 'Weitere Aktionen' })).not.toBeInTheDocument()
  })

  it('offers editing with waste_bin:update', async () => {
    permissions.mockReturnValue(new Set(['waste_bin:update']))
    renderInRouter(<BinDetail bin={fullBin} />)
    const link = await screen.findByRole('link', { name: /Behälter bearbeiten/ })
    expect(link).toHaveAttribute('href', `/bins/${BIN_FIRST_ID}/edit`)
  })

  it('deletes only after confirmation with waste_bin:delete', async () => {
    permissions.mockReturnValue(new Set(['waste_bin:delete']))
    const deleteBin = vi.spyOn(binApi, 'deleteBin').mockResolvedValue()
    const user = userEvent.setup()
    renderInRouter(<BinDetail bin={fullBin} />)

    await user.click(await screen.findByRole('button', { name: 'Weitere Aktionen' }))
    await user.click(await screen.findByRole('menuitem', { name: /Behälter löschen/ }))

    const dialog = await screen.findByRole('alertdialog')
    expect(within(dialog).getByText('Behälter B-0042 löschen?')).toBeInTheDocument()
    expect(deleteBin).not.toHaveBeenCalled()

    await user.click(within(dialog).getByRole('button', { name: /Löschen/ }))
    await waitFor(() => expect(deleteBin).toHaveBeenCalledWith({ binId: BIN_FIRST_ID }))
  })

  it('keeps the bin when the confirmation is cancelled', async () => {
    permissions.mockReturnValue(new Set(['waste_bin:delete']))
    const deleteBin = vi.spyOn(binApi, 'deleteBin').mockResolvedValue()
    const user = userEvent.setup()
    renderInRouter(<BinDetail bin={fullBin} />)

    await user.click(await screen.findByRole('button', { name: 'Weitere Aktionen' }))
    await user.click(await screen.findByRole('menuitem', { name: /Behälter löschen/ }))
    await user.click(
      within(await screen.findByRole('alertdialog')).getByRole('button', { name: /Abbrechen/ }),
    )

    await waitFor(() => expect(screen.queryByRole('alertdialog')).not.toBeInTheDocument())
    expect(deleteBin).not.toHaveBeenCalled()
  })
})

describe('BinDetail transfer', { timeout: 20_000 }, () => {
  const orgs = [
    { id: 'root', name: 'Green Ecolution', parentId: null, memberCount: 0 },
    { id: 'org-1', name: 'Stadt Flensburg', parentId: 'root', memberCount: 0 },
    { id: 'org-2', name: 'TBZ', parentId: 'root', memberCount: 0 },
  ]

  beforeEach(() => {
    vi.restoreAllMocks()
    permissions.mockReturnValue(new Set(['waste_bin:update', 'organization:read']))
    listOrganizations.mockResolvedValue(orgs)
    getMe.mockResolvedValue({
      id: 'me',
      organization: orgs[0],
      roles: [
        { id: 'r', name: 'Rolle', organizationId: 'root', permissions: ['waste_bin:update'] },
      ],
    })
  })

  it('moves the bin to the chosen organization', async () => {
    const transfer = vi.spyOn(binApi, 'transferBin').mockResolvedValue()
    const user = userEvent.setup()
    renderInRouter(<BinDetail bin={fullBin} />)

    await user.click(await screen.findByRole('button', { name: 'Weitere Aktionen' }))
    await user.click(
      await screen.findByRole('menuitem', { name: 'In andere Organisation verschieben' }),
    )
    await user.click(screen.getByRole('combobox', { name: /zielorganisation/i }))
    await user.click(screen.getByRole('option', { name: 'TBZ' }))
    await user.click(screen.getByRole('button', { name: 'Verschieben' }))

    await waitFor(() =>
      expect(transfer).toHaveBeenCalledWith({
        binId: BIN_FIRST_ID,
        transferRequest: { organizationId: 'org-2' },
      }),
    )
  })
})
