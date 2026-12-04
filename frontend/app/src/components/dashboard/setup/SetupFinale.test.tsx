import { use, useEffect, type RefObject } from 'react'
import { describe, expect, it, vi } from 'vitest'
import { fireEvent, render, screen, within } from '@testing-library/react'
import SetupFinale from './SetupFinale'
import { SetupPointerContext } from './setupPointer'

function PointerProbe({ onSeen }: { onSeen: (pointer: RefObject<boolean> | null) => void }) {
  const pointer = use(SetupPointerContext)
  useEffect(() => onSeen(pointer))
  return null
}

describe('SetupFinale', () => {
  const renderFinale = (onClose = vi.fn(), onShown = vi.fn()) =>
    render(
      <SetupFinale onClose={onClose} onShown={onShown}>
        {({ activeStep, onActiveStepChange }) => (
          <button type="button" data-testid="town" onClick={() => onActiveStepChange('station')}>
            {activeStep ?? 'none'}
          </button>
        )}
      </SetupFinale>,
    )

  it('tells that the town runs and what the start page shows from now on', () => {
    renderFinale()

    const region = screen.getByRole('region', { name: 'Deine Stadt läuft' })
    expect(
      within(region).getByText(
        'Alles ist eingerichtet. Ab jetzt zeigt dir die Startseite jeden Morgen, was ansteht und wo es brennt.',
      ),
    ).toBeInTheDocument()
    expect(within(region).getByTestId('town')).toHaveTextContent('none')
  })

  it('reports once that it is shown', () => {
    const onShown = vi.fn()
    renderFinale(vi.fn(), onShown)

    fireEvent.click(screen.getByTestId('town'))

    expect(onShown).toHaveBeenCalledTimes(1)
  })

  it('lends the town a shared active step', () => {
    renderFinale()

    fireEvent.click(screen.getByTestId('town'))

    expect(screen.getByTestId('town')).toHaveTextContent('station')
  })

  it('closes with "Zur Startseite" and with the X', () => {
    const onClose = vi.fn()
    renderFinale(onClose)

    fireEvent.click(screen.getByRole('button', { name: 'Zur Startseite' }))
    fireEvent.click(screen.getByRole('button', { name: 'Einrichtung schließen' }))

    expect(onClose).toHaveBeenCalledTimes(2)
  })

  it('tells the town whether the pointer is over the setup', () => {
    const seen = { pointer: null as RefObject<boolean> | null }
    render(
      <SetupFinale onClose={vi.fn()} onShown={vi.fn()}>
        {() => (
          <PointerProbe
            onSeen={(pointer) => {
              seen.pointer = pointer
            }}
          />
        )}
      </SetupFinale>,
    )
    const region = screen.getByRole('region', { name: 'Deine Stadt läuft' })

    fireEvent.pointerEnter(region)
    expect(seen.pointer?.current).toBe(true)
    fireEvent.pointerLeave(region)
    expect(seen.pointer?.current).toBe(false)
  })

  it('takes the keyboard focus onto "Zur Startseite" when a message handed it on', () => {
    render(
      <SetupFinale onClose={vi.fn()} onShown={vi.fn()} takeFocus>
        {() => null}
      </SetupFinale>,
    )

    expect(screen.getByRole('button', { name: 'Zur Startseite' })).toHaveFocus()
  })

  it('puts the X right after the message, before the town', () => {
    renderFinale()

    const close = screen.getByRole('button', { name: 'Einrichtung schließen' })
    const heading = screen.getByRole('heading', { name: 'Deine Stadt läuft' })
    expect(heading.compareDocumentPosition(close)).toBe(Node.DOCUMENT_POSITION_FOLLOWING)
    expect(close.compareDocumentPosition(screen.getByTestId('town'))).toBe(
      Node.DOCUMENT_POSITION_FOLLOWING,
    )
  })
})
