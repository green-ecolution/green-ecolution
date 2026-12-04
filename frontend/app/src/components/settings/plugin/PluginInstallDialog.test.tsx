import type { ComponentProps } from 'react'
import { render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { describe, expect, it, vi } from 'vitest'
import { PluginInstallDialog } from './PluginInstallDialog'

vi.mock('@green-ecolution/module-kit/modules/registry', async () => ({
  moduleManifests: [
    (await import('@green-ecolution/module-kit/testing/probeManifest')).probeResourcesModule(),
  ],
}))

const renderDialog = (props: Partial<ComponentProps<typeof PluginInstallDialog>> = {}) =>
  render(
    <PluginInstallDialog
      open
      organizationId="org-1"
      onSubmit={vi.fn()}
      onOpenChange={vi.fn()}
      {...props}
    />,
  )

const fillAndSubmit = async ({ slug, name }: { slug: string; name: string }) => {
  const user = userEvent.setup()
  await user.type(screen.getByLabelText(/slug/i), slug)
  await user.type(screen.getByLabelText(/name/i), name)
  await user.click(screen.getByRole('button', { name: /installieren/i }))
}

const pluginMatrixOf = () => within(screen.getByRole('group', { name: /rechte des plugins/i }))

const accessMatrixOf = () =>
  within(screen.getByRole('group', { name: /zugriffsrechte für die ansicht/i }))

/**
 * Every case here renders the whole dialog — a Radix Dialog around two 10×4
 * permission matrices, 80 checkboxes — and drives it through user-event. That
 * costs about a second per test on an idle machine, which leaves too little
 * room under the 5s default once the full suite saturates the CPU: tests here
 * timed out in a parallel run while passing on their own.
 */
describe('PluginInstallDialog', { timeout: 20_000 }, () => {
  it('has no organization field and submits the given organization', async () => {
    const onSubmit = vi.fn()
    renderDialog({ organizationId: 'amt', onSubmit })
    expect(screen.queryByRole('combobox', { name: /organisation/i })).not.toBeInTheDocument()
    await fillAndSubmit({ slug: 'kataster', name: 'Kataster' })
    expect(onSubmit).toHaveBeenCalledWith(expect.objectContaining({ organizationId: 'amt' }))
  })

  it('mirrors the plugin permissions into the access permissions until they are edited', async () => {
    const user = userEvent.setup()
    render(
      <PluginInstallDialog open organizationId="org-1" onSubmit={vi.fn()} onOpenChange={vi.fn()} />,
    )

    await user.click(pluginMatrixOf().getByRole('checkbox', { name: /dinge.*anlegen/i }))

    expect(accessMatrixOf().getByRole('checkbox', { name: /dinge.*anlegen/i })).toBeChecked()
  })

  it('stops mirroring once the access permissions were touched', async () => {
    const user = userEvent.setup()
    render(
      <PluginInstallDialog open organizationId="org-1" onSubmit={vi.fn()} onOpenChange={vi.fn()} />,
    )

    await user.click(accessMatrixOf().getByRole('checkbox', { name: /dinge.*lesen/i }))
    await user.click(pluginMatrixOf().getByRole('checkbox', { name: /dinge.*anlegen/i }))

    expect(accessMatrixOf().getByRole('checkbox', { name: /dinge.*anlegen/i })).not.toBeChecked()
  })

  it('rejects a non-https external url', async () => {
    const user = userEvent.setup()
    const onSubmit = vi.fn()
    render(
      <PluginInstallDialog
        open
        organizationId="org-1"
        onSubmit={onSubmit}
        onOpenChange={vi.fn()}
      />,
    )

    await user.type(screen.getByLabelText(/slug/i), 'acme')
    await user.type(screen.getByLabelText(/name/i), 'Acme')
    // Keyboard rather than two clicks: opening the Radix listbox by pointer
    // and clicking an option inside its portal is slow enough in jsdom to
    // push this test past the default timeout when the suite runs in parallel.
    screen.getByRole('combobox', { name: /ansicht/i }).focus()
    await user.keyboard('{Enter}{ArrowDown}{Enter}')
    await user.type(screen.getByLabelText(/adresse/i), 'http://plugin.example.com')
    await user.click(screen.getByRole('button', { name: /installieren/i }))

    expect(onSubmit).not.toHaveBeenCalled()
    expect(screen.getByText(/https/i)).toBeVisible()
  })

  it('keeps an access permission the plugin itself does not hold', async () => {
    // The import shape: a plugin that only imports (needs thing:create/update/delete)
    // but whose status view should only require thing:read, so anyone allowed to look at
    // an import log doesn't also need delete rights. The two sets must not be coupled in
    // either direction.
    const user = userEvent.setup()
    const onSubmit = vi.fn()
    render(
      <PluginInstallDialog
        open
        organizationId="org-1"
        onSubmit={onSubmit}
        onOpenChange={vi.fn()}
      />,
    )

    await user.type(screen.getByLabelText(/slug/i), 'kataster')
    await user.type(screen.getByLabelText(/name/i), 'TBZ Baumkataster')

    // Grants the access requirement directly, without the plugin ever holding it.
    await user.click(accessMatrixOf().getByRole('checkbox', { name: /dinge.*lesen/i }))

    await user.click(screen.getByRole('button', { name: /installieren/i }))

    expect(onSubmit).toHaveBeenCalledWith(
      expect.objectContaining({
        permissions: [],
        requiredPermissions: ['thing:read'],
      }),
    )
  })

  it('submits the granted device capabilities', async () => {
    const user = userEvent.setup()
    const onSubmit = vi.fn()
    render(
      <PluginInstallDialog
        open
        organizationId="org-1"
        onSubmit={onSubmit}
        onOpenChange={vi.fn()}
      />,
    )

    await user.type(screen.getByLabelText(/slug/i), 'sensor-setup')
    await user.type(screen.getByLabelText(/name/i), 'Sensor-Einrichtung')
    // The capabilities only appear once the plugin has a view.
    screen.getByRole('combobox', { name: /ansicht/i }).focus()
    await user.keyboard('{Enter}{ArrowDown}{Enter}')
    await user.type(screen.getByLabelText(/adresse/i), 'https://sensor-setup.example.org')
    await user.click(screen.getByRole('checkbox', { name: /kamera/i }))
    await user.click(screen.getByRole('checkbox', { name: /bluetooth/i }))
    await user.click(screen.getByRole('button', { name: /installieren/i }))

    expect(onSubmit).toHaveBeenCalledWith(
      expect.objectContaining({ deviceCapabilities: ['camera', 'bluetooth'] }),
    )
  })
})
