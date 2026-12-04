import { use, useEffect, type ReactNode, type RefObject } from 'react'
import { describe, expect, it, vi } from 'vitest'
import { fireEvent, render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { probeKey, probeModule } from '@green-ecolution/module-kit/testing/probeManifest'
import type { DashboardTotalResponse } from '@green-ecolution/backend-client'
import { SetupPointerContext } from './setupPointer'
import { setupSteps } from './setupSteps'

vi.mock('@tanstack/react-router', () => ({
  Link: ({
    children,
    to,
    params = {},
    ...rest
  }: {
    children?: ReactNode
    to: string
    params?: Record<string, string>
  }) => (
    <a href={to.replace(/\$(\w+)/g, (_, name: string) => params[name] ?? '')} {...rest}>
      {children}
    </a>
  ),
}))

const { default: SetupChecklist } = await import('./SetupChecklist')

const stationDone: DashboardTotalResponse[] = [{ module: null, kind: 'station', count: 1 }]

const stepsFor = (can: (permission: string) => boolean, totals: DashboardTotalResponse[] = []) =>
  setupSteps({
    orgId: 'org-1',
    activeModules: 1,
    totals,
    manifests: [
      probeModule('alpha', {
        dashboard: {
          setupStep: {
            titleKey: probeKey('target.label'),
            textKey: probeKey('detail.title'),
            actionKey: probeKey('detail.title'),
            link: { to: '/alpha/new' },
            totalKind: 'thing',
            permission: 'thing:create',
          },
        },
      }),
    ],
    can,
  })

const close = () => undefined

function PointerProbe({ onSeen }: { onSeen: (pointer: RefObject<boolean> | null) => void }) {
  const pointer = use(SetupPointerContext)
  useEffect(() => onSeen(pointer))
  return null
}

describe('SetupChecklist', () => {
  it('shows no step done for a fresh tenant with action links', () => {
    render(<SetupChecklist steps={stepsFor(() => true)} onClose={close} />)

    expect(
      screen.getByRole('heading', { name: 'Richte deinen Betriebshof ein' }),
    ).toBeInTheDocument()
    expect(screen.getByText('0 von 3 Schritten erledigt')).toBeInTheDocument()
    expect(
      screen.getByRole('progressbar', { name: 'Fortschritt der Einrichtung' }),
    ).toHaveAttribute('aria-valuenow', '0')
    expect(screen.getByRole('link', { name: 'Station anlegen' })).toHaveAttribute(
      'href',
      '/settings/organization/org-1/stations',
    )
    expect(screen.getByRole('link', { name: 'Fahrzeug anlegen' })).toHaveAttribute(
      'href',
      '/vehicles/new',
    )
    expect(screen.getByText('Empfohlen')).toBeInTheDocument()
  })

  it('shows a step without right without link and with a hint', () => {
    render(
      <SetupChecklist
        steps={stepsFor((permission) => permission !== 'vehicle:create')}
        onClose={close}
      />,
    )

    expect(screen.queryByRole('link', { name: 'Fahrzeug anlegen' })).not.toBeInTheDocument()
    const row = screen.getByText('Fahrzeug anlegen').closest('li')!
    expect(
      within(row).getByText('Das kann die Verwaltung deines Betriebshofs erledigen.'),
    ).toBeInTheDocument()
  })

  it('offers no action for a finished step', () => {
    render(<SetupChecklist steps={stepsFor(() => true, stationDone)} onClose={close} />)

    expect(screen.queryByRole('link', { name: 'Station anlegen' })).not.toBeInTheDocument()
    expect(screen.getByText('1 von 3 Schritten erledigt')).toBeInTheDocument()
  })

  it('lets the keyboard activate a finished step that has no link', async () => {
    render(
      <SetupChecklist steps={stepsFor(() => true, stationDone)} onClose={close}>
        {({ activeStep }) => <p data-testid="active">{activeStep ?? 'none'}</p>}
      </SetupChecklist>,
    )

    const done = screen.getAllByRole('button', { name: 'Station anlegen' })[0]
    await userEvent.tab()
    while (document.activeElement !== done) await userEvent.tab()
    expect(screen.getByTestId('active')).toHaveTextContent('station')
    await userEvent.tab()
    expect(screen.getByTestId('active')).not.toHaveTextContent('station')
  })

  it('keeps a hovered row active when its focus leaves', async () => {
    render(
      <SetupChecklist steps={stepsFor(() => true)} onClose={close}>
        {({ activeStep }) => <p data-testid="active">{activeStep ?? 'none'}</p>}
      </SetupChecklist>,
    )

    const title = screen.getByRole('button', { name: 'Fahrzeug anlegen' })
    await userEvent.hover(title)
    fireEvent.focus(title)
    fireEvent.blur(title)
    expect(screen.getByTestId('active')).toHaveTextContent('vehicle')
  })

  it('renders the slot and reports the hovered step to it', async () => {
    render(
      <SetupChecklist steps={stepsFor(() => true)} onClose={close}>
        {({ activeStep, onActiveStepChange }) => (
          <div>
            <p data-testid="active">{activeStep ?? 'none'}</p>
            <button type="button" onClick={() => onActiveStepChange('sensor')}>
              Sensor markieren
            </button>
          </div>
        )}
      </SetupChecklist>,
    )

    expect(screen.getByTestId('active')).toHaveTextContent('none')
    const title = screen.getByRole('button', { name: 'Station anlegen' })
    await userEvent.hover(title)
    expect(screen.getByTestId('active')).toHaveTextContent('station')
    await userEvent.unhover(title)
    await userEvent.click(screen.getByRole('button', { name: 'Sensor markieren' }))
    expect(screen.getByTestId('active')).toHaveTextContent('sensor')
  })

  it('tells the slot whether the pointer is over the setup, list included', () => {
    const seen = { pointer: null as RefObject<boolean> | null }
    render(
      <SetupChecklist steps={stepsFor(() => true)} onClose={close}>
        {() => (
          <PointerProbe
            onSeen={(pointer) => {
              seen.pointer = pointer
            }}
          />
        )}
      </SetupChecklist>,
    )
    const section = screen.getByRole('region', { name: 'Richte deinen Betriebshof ein' })

    fireEvent.pointerEnter(section)
    expect(seen.pointer?.current).toBe(true)
    fireEvent.pointerLeave(section)
    expect(seen.pointer?.current).toBe(false)
  })

  it('takes the keyboard focus onto the row of the step a message handed it to without activating it', () => {
    const steps = stepsFor(() => true, stationDone)
    const slot = ({ activeStep }: { activeStep: string | null }) => (
      <p data-testid="active">{activeStep ?? 'none'}</p>
    )
    const { rerender } = render(
      <SetupChecklist steps={steps} onClose={close}>
        {slot}
      </SetupChecklist>,
    )
    expect(document.body).toHaveFocus()

    rerender(
      <SetupChecklist steps={steps} onClose={close} focusStep="station">
        {slot}
      </SetupChecklist>,
    )

    const title = screen.getAllByRole('button', { name: 'Station anlegen' })[0]
    expect(title.closest('li')).toHaveFocus()
    expect(screen.getByTestId('active')).toHaveTextContent('none')
  })

  it('closes through the button in the card', async () => {
    const onClose = vi.fn()
    render(<SetupChecklist steps={stepsFor(() => true)} onClose={onClose} />)

    const section = screen.getByRole('region', { name: 'Richte deinen Betriebshof ein' })
    await userEvent.click(within(section).getByRole('button', { name: 'Einrichtung schließen' }))
    expect(onClose).toHaveBeenCalledOnce()
  })

  it('puts the X right after the title block, before the steps and the slot', () => {
    render(
      <SetupChecklist steps={stepsFor(() => true)} onClose={close}>
        <p data-testid="slot">Stadt</p>
      </SetupChecklist>,
    )

    const closeButton = screen.getByRole('button', { name: 'Einrichtung schließen' })
    const intro = screen.getByText(/Jeder Schritt baut ein Stück deiner Stadt/)
    const following = Node.DOCUMENT_POSITION_FOLLOWING
    expect(intro.compareDocumentPosition(closeButton)).toBe(following)
    expect(closeButton.compareDocumentPosition(screen.getByRole('progressbar'))).toBe(following)
    expect(closeButton.compareDocumentPosition(screen.getByTestId('slot'))).toBe(following)
  })
})
