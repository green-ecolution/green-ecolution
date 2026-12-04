import { describe, it, expect, vi, beforeAll } from 'vitest'
import type { TFunction } from 'i18next'
import { render, screen, userEvent } from '@green-ecolution/module-kit/testing/utils'
import { getI18n } from '@green-ecolution/module-kit/lib/i18n/instance'
import { UNRESTRICTED } from '@green-ecolution/module-kit/lib/auth/permissions'
import {
  probeResource,
  probeResourcesModule,
} from '@green-ecolution/module-kit/testing/probeManifest'
import { permissionAreasFor } from '@green-ecolution/module-kit/lib/auth/permissionAreas'
import RoleAreaCard from './RoleAreaCard'

let t: TFunction<'settings'>
beforeAll(() => {
  t = getI18n().getFixedT('de', 'settings')
})

const thingArea = () =>
  permissionAreasFor(t, [probeResourcesModule()]).find(
    (area) => area.resource === probeResource('thing'),
  )!

const renderCard = (overrides: Partial<React.ComponentProps<typeof RoleAreaCard>> = {}) => {
  const props: React.ComponentProps<typeof RoleAreaCard> = {
    area: thingArea(),
    permissions: new Set(['thing:read', 'thing:create', 'thing:update']),
    grantable: UNRESTRICTED,
    onLevelChange: vi.fn(),
    onActionToggle: vi.fn(),
    ...overrides,
  }
  render(<RoleAreaCard {...props} />)
  return props
}

describe('RoleAreaCard', () => {
  it('shows the area label, description and active count', () => {
    renderCard()
    expect(screen.getByText('Dinge')).toBeInTheDocument()
    expect(screen.getByText('Dinge & Orte')).toBeInTheDocument()
    expect(screen.getByText('3 von 4 Aktionen aktiv')).toBeInTheDocument()
  })

  it('preselects the level matching the permission set', () => {
    renderCard()
    expect(screen.getByRole('radio', { name: 'Bearbeiten' })).toBeChecked()
  })

  it('marks a set matching no preset as individuell', () => {
    renderCard({ permissions: new Set(['thing:read', 'thing:delete']) })
    expect(screen.getByText('Individuell')).toBeInTheDocument()
    for (const radio of screen.getAllByRole('radio')) {
      expect(radio).not.toBeChecked()
    }
  })

  it('reports the chosen level', async () => {
    const props = renderCard()
    await userEvent.click(screen.getByRole('radio', { name: 'Verwalten' }))
    expect(props.onLevelChange).toHaveBeenCalledWith('manage')
  })

  it('keeps the actions collapsed until asked', async () => {
    renderCard()
    expect(screen.queryByRole('switch', { name: /Dinge ansehen/ })).not.toBeInTheDocument()
    await userEvent.click(screen.getByRole('button', { name: 'Aktionen für Dinge anzeigen' }))
    expect(screen.getByRole('switch', { name: /Dinge ansehen/ })).toBeInTheDocument()
  })

  it('reports a toggled action', async () => {
    const props = renderCard()
    await userEvent.click(screen.getByRole('button', { name: 'Aktionen für Dinge anzeigen' }))
    await userEvent.click(screen.getByRole('switch', { name: /Ding löschen/ }))
    expect(props.onActionToggle).toHaveBeenCalledWith('thing:delete')
  })

  it('disables actions the caller cannot grant', async () => {
    renderCard({ grantable: new Set(['thing:read']) })
    await userEvent.click(screen.getByRole('button', { name: 'Aktionen für Dinge anzeigen' }))
    expect(screen.getByRole('switch', { name: /Dinge ansehen/ })).toBeEnabled()
    expect(screen.getByRole('switch', { name: /Ding löschen/ })).toBeDisabled()
  })

  it('disables everything in read-only mode', async () => {
    renderCard({ readOnly: true })
    expect(screen.getByRole('radio', { name: 'Verwalten' })).toBeDisabled()
    await userEvent.click(screen.getByRole('button', { name: 'Aktionen für Dinge anzeigen' }))
    expect(screen.getByRole('switch', { name: /Dinge ansehen/ })).toBeDisabled()
  })
})
