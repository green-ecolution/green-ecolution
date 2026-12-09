import { beforeEach, describe, expect, it, vi } from 'vitest'
import { screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import type { Permissions } from '@green-ecolution/module-kit/lib/auth/permissions'
import { renderInRouter } from '@green-ecolution/module-kit/testing/router'
import { activateModules } from '../../testing/probeTask'

vi.stubEnv('VITE_AUTH_BYPASS', 'true')

const permissions = vi.fn((): Permissions => new Set<string>())

vi.mock('@green-ecolution/module-kit/lib/auth/usePermissions', () => ({
  usePermissions: () => permissions(),
}))

const { default: TreesMapToolbar } = await import('./TreesMapToolbar')

describe('TreesMapToolbar', () => {
  beforeEach(() => {
    permissions.mockReturnValue(new Set<string>())
    activateModules()
  })

  it('the_toolbar_leads_who_may_create_trees_to_a_new_tree', async () => {
    permissions.mockReturnValue(new Set(['tree:create']))
    renderInRouter(<TreesMapToolbar />)

    await userEvent.click(await screen.findByRole('button', { name: 'Kataster-Einstellungen' }))

    expect(
      await screen.findByRole('link', { name: /Neuen Baum manuell hinzufügen/ }),
    ).toHaveAttribute('href', '/map/trees/new')
  })

  it('the_toolbar_stays_away_without_choices_or_create_permission', async () => {
    renderInRouter(
      <>
        <span>map</span>
        <TreesMapToolbar />
      </>,
    )

    await screen.findByText('map')
    expect(screen.queryByRole('button', { name: 'Kataster-Einstellungen' })).not.toBeInTheDocument()
    expect(screen.queryByRole('combobox')).not.toBeInTheDocument()
  })
})
