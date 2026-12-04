import type { ReactNode } from 'react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { act, fireEvent, render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import type { ModuleManifest } from '@green-ecolution/module-kit/modules/types'
import { probeModule, probeSetupStep } from '@green-ecolution/module-kit/testing/probeManifest'
import type { DashboardTotalResponse } from '@green-ecolution/backend-client'
import { setupSteps, type SetupStep, type SetupStepKey } from './setupSteps'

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

const active = vi.hoisted(() => ({ manifests: [] as ModuleManifest[] }))

vi.mock('@green-ecolution/module-kit/modules/useActiveModules', () => ({
  useActiveModules: () => ({ manifests: active.manifests, isActive: () => true }),
}))

const { SetupMessageCard } = await import('./SetupMessages')
const { MESSAGE_SECONDS, pendingMessages, townStepsOf } = await import('./messageQueue')

const alpha = probeModule('alpha', { dashboard: { setupStep: probeSetupStep('alpha') } })

const stepsWith = (
  totals: DashboardTotalResponse[],
  can: (permission: string) => boolean = () => true,
): SetupStep[] => setupSteps({ orgId: 'org-1', activeModules: 1, totals, manifests: [alpha], can })

const total = (kind: string, count: number, module: string | null = null) => ({
  module,
  kind,
  count,
})

const stationDone = () =>
  stepsWith([
    total('thing', 0, 'alpha'),
    total('station', 1),
    total('vehicle', 0),
    total('sensor', 0),
  ])

const stepOf = (steps: readonly SetupStep[], key: SetupStepKey) =>
  steps.find((step) => step.key === key)!

const reducedMotion = (reduce: boolean) =>
  vi.spyOn(window, 'matchMedia').mockImplementation((query: string) => ({
    matches: reduce && query === '(prefers-reduced-motion: reduce)',
    media: query,
    onchange: null,
    addListener: vi.fn(),
    removeListener: vi.fn(),
    addEventListener: vi.fn(),
    removeEventListener: vi.fn(),
    dispatchEvent: vi.fn(),
  }))

describe('pendingMessages', () => {
  const setup = (phase: 'hidden' | 'setup' | 'finale') => ({
    phase,
    steps: stepsWith([total('thing', 3, 'alpha'), total('station', 1), total('vehicle', 0)]),
    announcements: ['objects:alpha'] as SetupStepKey[],
    celebrations: ['objects:alpha', 'station'] as SetupStepKey[],
  })

  it('puts the announcements before the celebrations', () => {
    expect(pendingMessages(setup('setup')).map(({ kind, step }) => [kind, step.key])).toEqual([
      ['announce', 'objects:alpha'],
      ['celebrate', 'objects:alpha'],
      ['celebrate', 'station'],
    ])
  })

  it('runs them in the finale too', () => {
    expect(pendingMessages(setup('finale'))).toHaveLength(3)
  })

  it('shows none while the setup is hidden', () => {
    expect(pendingMessages(setup('hidden'))).toEqual([])
  })
})

describe('townStepsOf', () => {
  const steps = stepsWith([total('thing', 3, 'alpha'), total('station', 1), total('vehicle', 1)])
  const done = (list: readonly SetupStep[]) =>
    list.filter((step) => step.done).map(({ key }) => key)
  const pending = pendingMessages({
    phase: 'setup',
    steps,
    announcements: ['objects:alpha'],
    celebrations: ['objects:alpha', 'vehicle'],
  })

  it('keeps every step that waits for its message open in the town', () => {
    expect(done(townStepsOf(steps, pending, null))).toEqual(['station'])
  })

  it('keeps an announced module open until its own celebration begins', () => {
    expect(done(townStepsOf(steps, pending, pending[0]))).toEqual(['station'])
    expect(done(townStepsOf(steps, pending.slice(1), pending[1]))).toEqual([
      'objects:alpha',
      'station',
    ])
  })

  it('shows the steps unchanged once no message waits', () => {
    expect(townStepsOf(steps, [], null)).toEqual(steps)
  })
})

describe('SetupMessageCard', () => {
  beforeEach(() => {
    active.manifests = [alpha]
    reducedMotion(false)
  })

  afterEach(() => {
    vi.useRealTimers()
    vi.restoreAllMocks()
    vi.unstubAllGlobals()
  })

  const celebrate = (steps: SetupStep[], key: SetupStepKey) =>
    ({ kind: 'celebrate', step: stepOf(steps, key) }) as const

  /** An observer that reports `onScreen` right away; the returned function reports again. */
  const observeCard = (onScreen: boolean) => {
    const reports: ((isIntersecting: boolean) => void)[] = []
    vi.stubGlobal(
      'IntersectionObserver',
      class {
        constructor(report: IntersectionObserverCallback) {
          reports.push((isIntersecting) =>
            report(
              [{ isIntersecting } as IntersectionObserverEntry],
              this as unknown as IntersectionObserver,
            ),
          )
        }
        observe() {
          reports[reports.length - 1]?.(onScreen)
        }
        disconnect = vi.fn()
      },
    )
    return (isIntersecting: boolean) =>
      act(() => reports.forEach((report) => report(isIntersecting)))
  }

  it('names the place and the success and offers the next open step', () => {
    const steps = stationDone()
    render(
      <SetupMessageCard message={celebrate(steps, 'station')} steps={steps} onContinue={vi.fn()} />,
    )

    expect(screen.getByText('Betriebshof')).toBeInTheDocument()
    expect(
      screen.getByText('Die Station steht. Hier starten und enden eure Touren.'),
    ).toBeInTheDocument()
    expect(screen.getByRole('link', { name: 'Nächster Schritt: Prüfobjekt' })).toHaveAttribute(
      'href',
      '/alpha/new',
    )
  })

  it('ends with "Weiter" and with the link to the next step', async () => {
    const steps = stationDone()
    const onContinue = vi.fn()
    render(
      <SetupMessageCard
        message={celebrate(steps, 'station')}
        steps={steps}
        onContinue={onContinue}
      />,
    )

    await userEvent.click(screen.getByRole('button', { name: 'Weiter' }))
    fireEvent.click(screen.getByRole('link', { name: 'Nächster Schritt: Prüfobjekt' }))

    expect(onContinue).toHaveBeenNthCalledWith(1, false)
    expect(onContinue).toHaveBeenNthCalledWith(2, false)
  })

  it('hands the focus on only when "Weiter" is pressed by keyboard', async () => {
    const steps = stationDone()
    const onContinue = vi.fn()
    render(
      <SetupMessageCard
        message={celebrate(steps, 'station')}
        steps={steps}
        onContinue={onContinue}
      />,
    )

    screen.getByRole('button', { name: 'Weiter' }).focus()
    await userEvent.keyboard('{Enter}')

    expect(onContinue).toHaveBeenCalledWith(true)
  })

  it('takes the keyboard focus onto "Weiter" when the one before handed it on', () => {
    const steps = stationDone()
    render(
      <SetupMessageCard
        message={celebrate(steps, 'station')}
        steps={steps}
        onContinue={vi.fn()}
        takeFocus
      />,
    )

    expect(screen.getByRole('button', { name: 'Weiter' })).toHaveFocus()
  })

  it('leaves the focus where it is otherwise', () => {
    const steps = stationDone()
    render(
      <SetupMessageCard message={celebrate(steps, 'station')} steps={steps} onContinue={vi.fn()} />,
    )

    expect(document.body).toHaveFocus()
  })

  it(`ends by itself after ${MESSAGE_SECONDS} seconds`, () => {
    vi.useFakeTimers()
    const steps = stationDone()
    const onContinue = vi.fn()
    render(
      <SetupMessageCard
        message={celebrate(steps, 'station')}
        steps={steps}
        onContinue={onContinue}
      />,
    )

    act(() => {
      vi.advanceTimersByTime(MESSAGE_SECONDS * 1000 - 100)
    })
    expect(onContinue).not.toHaveBeenCalled()
    act(() => {
      vi.advanceTimersByTime(100)
    })
    expect(onContinue).toHaveBeenCalledTimes(1)
    expect(onContinue).toHaveBeenCalledWith(false)
  })

  it('holds the time while the pointer rests on the card', () => {
    vi.useFakeTimers()
    const steps = stationDone()
    const onContinue = vi.fn()
    render(
      <SetupMessageCard
        message={celebrate(steps, 'station')}
        steps={steps}
        onContinue={onContinue}
      />,
    )
    const card = screen.getByText('Betriebshof').closest('[data-message]')!

    act(() => {
      vi.advanceTimersByTime(3000)
    })
    fireEvent.pointerEnter(card)
    act(() => {
      vi.advanceTimersByTime(10_000)
    })
    expect(onContinue).not.toHaveBeenCalled()

    fireEvent.pointerLeave(card)
    act(() => {
      vi.advanceTimersByTime(2000)
    })
    expect(onContinue).toHaveBeenCalledTimes(1)
  })

  it('holds the time while the card is off screen and runs on once it is on screen', () => {
    vi.useFakeTimers()
    const report = observeCard(false)
    const steps = stationDone()
    const onContinue = vi.fn()
    render(
      <SetupMessageCard
        message={celebrate(steps, 'station')}
        steps={steps}
        onContinue={onContinue}
      />,
    )

    act(() => {
      vi.advanceTimersByTime(MESSAGE_SECONDS * 1000 * 4)
    })
    expect(onContinue).not.toHaveBeenCalled()

    report(true)
    act(() => {
      vi.advanceTimersByTime(MESSAGE_SECONDS * 1000 - 100)
    })
    expect(onContinue).not.toHaveBeenCalled()
    act(() => {
      vi.advanceTimersByTime(100)
    })
    expect(onContinue).toHaveBeenCalledTimes(1)
  })

  it('holds the time while the page is hidden', () => {
    vi.useFakeTimers()
    vi.spyOn(document, 'visibilityState', 'get').mockReturnValue('hidden')
    const steps = stationDone()
    const onContinue = vi.fn()
    render(
      <SetupMessageCard
        message={celebrate(steps, 'station')}
        steps={steps}
        onContinue={onContinue}
      />,
    )

    act(() => {
      vi.advanceTimersByTime(MESSAGE_SECONDS * 1000 * 4)
    })
    expect(onContinue).not.toHaveBeenCalled()

    vi.spyOn(document, 'visibilityState', 'get').mockReturnValue('visible')
    act(() => {
      document.dispatchEvent(new Event('visibilitychange'))
    })
    act(() => {
      vi.advanceTimersByTime(MESSAGE_SECONDS * 1000)
    })
    expect(onContinue).toHaveBeenCalledTimes(1)
  })

  it('waits for "Weiter" under reduced motion', () => {
    vi.useFakeTimers()
    vi.restoreAllMocks()
    reducedMotion(true)
    const steps = stationDone()
    const onContinue = vi.fn()
    render(
      <SetupMessageCard
        message={celebrate(steps, 'station')}
        steps={steps}
        onContinue={onContinue}
      />,
    )

    act(() => {
      vi.advanceTimersByTime(60_000)
    })
    expect(onContinue).not.toHaveBeenCalled()
    fireEvent.click(screen.getByRole('button', { name: 'Weiter' }))
    expect(onContinue).toHaveBeenCalledTimes(1)
  })

  it('offers no next step when the caller may do none of the open ones', () => {
    const steps = stepsWith(
      [total('thing', 0, 'alpha'), total('station', 1), total('vehicle', 0), total('sensor', 0)],
      () => false,
    )
    render(
      <SetupMessageCard message={celebrate(steps, 'station')} steps={steps} onContinue={vi.fn()} />,
    )

    expect(screen.queryByRole('link')).not.toBeInTheDocument()
    expect(screen.getByRole('button', { name: 'Weiter' })).toBeInTheDocument()
  })

  it('offers no optional step after the last mandatory one, so "Weiter" leads to the finale', () => {
    const steps = stepsWith([
      total('thing', 2, 'alpha'),
      total('station', 1),
      total('vehicle', 1),
      total('sensor', 0),
    ])
    expect(stepOf(steps, 'sensor')).toMatchObject({ known: true, done: false })
    render(
      <SetupMessageCard message={celebrate(steps, 'vehicle')} steps={steps} onContinue={vi.fn()} />,
    )

    expect(screen.queryByRole('link')).not.toBeInTheDocument()
    expect(screen.getByRole('button', { name: 'Weiter' })).toBeInTheDocument()
  })

  it("celebrates a module step with the module's own sentence", () => {
    const steps = stepsWith([total('thing', 2, 'alpha'), total('station', 1), total('vehicle', 0)])
    render(
      <SetupMessageCard
        message={celebrate(steps, 'objects:alpha')}
        steps={steps}
        onContinue={vi.fn()}
      />,
    )

    expect(screen.getByText('Prüfplatz')).toBeInTheDocument()
    expect(screen.getByText('Die Dinge stehen.')).toBeInTheDocument()
    expect(screen.getByRole('link', { name: 'Nächster Schritt: Fahrzeug anlegen' })).toBeVisible()
  })

  it('announces a new module with its name, its sentence and its step', () => {
    const steps = stepsWith([total('thing', 0, 'alpha'), total('station', 1), total('vehicle', 0)])
    render(
      <SetupMessageCard
        message={{ kind: 'announce', step: stepOf(steps, 'objects:alpha') }}
        steps={steps}
        onContinue={vi.fn()}
      />,
    )

    expect(screen.getByText('Neu in deiner Stadt: Probe')).toBeInTheDocument()
    expect(screen.getByText('Die Prüfung zieht in die Stadt.')).toBeInTheDocument()
    expect(screen.getByRole('link', { name: 'Nächster Schritt: Prüfobjekt' })).toHaveAttribute(
      'href',
      '/alpha/new',
    )
  })
})
