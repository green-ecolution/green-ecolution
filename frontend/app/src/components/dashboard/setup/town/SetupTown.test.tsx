import { useState } from 'react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { fireEvent, render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { setupSteps, type SetupStepKey } from '../setupSteps'
import type { Town } from './buildTown'

const fakeTown = vi.hoisted(() => ({
  created: 0,
  fail: false,
  advance: vi.fn(),
  render: vi.fn(),
  dispose: vi.fn(),
}))

vi.mock('./buildTown', () => ({
  createTown: (): Town => {
    if (fakeTown.fail) throw new Error('Error creating WebGL context')
    fakeTown.created++
    return {
      resize: () => ({
        modules: [100, 80],
        objects: [300, 90],
        station: [90, 260],
        vehicle: [180, 330],
        sensor: [280, 240],
      }),
      advance: fakeTown.advance,
      render: fakeTown.render,
      pick: () => null,
      dispose: fakeTown.dispose,
    }
  },
}))

const { default: SetupTown } = await import('./SetupTown')

const steps = setupSteps({
  orgId: 'org-1',
  activeModules: 1,
  totals: new Map([['station', 2]]),
  manifests: [],
  can: () => true,
})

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

// A browser's observer reports the first size right after observe(); the jsdom stub never does.
class ReportingResizeObserver {
  callback: ResizeObserverCallback
  unobserve = vi.fn()
  disconnect = vi.fn()
  constructor(callback: ResizeObserverCallback) {
    this.callback = callback
  }
  observe() {
    this.callback([], this)
  }
}

const withWebGl = () => {
  vi.stubGlobal('WebGLRenderingContext', class {})
  vi.stubGlobal('ResizeObserver', ReportingResizeObserver)
}

function SharedHover({ onHover }: { onHover?: (key: SetupStepKey | null) => void }) {
  const [hovered, setHovered] = useState<SetupStepKey | null>(null)
  return (
    <>
      <span data-testid="hovered">{hovered ?? 'none'}</span>
      <SetupTown
        steps={steps}
        hovered={hovered}
        onHover={(key) => {
          onHover?.(key)
          setHovered(key)
        }}
      />
    </>
  )
}

describe('SetupTown', () => {
  beforeEach(() => {
    fakeTown.created = 0
    fakeTown.fail = false
    fakeTown.advance.mockClear()
    fakeTown.render.mockClear()
    fakeTown.dispose.mockClear()
    reducedMotion(false)
  })

  afterEach(() => {
    vi.unstubAllGlobals()
    vi.restoreAllMocks()
  })

  it('falls back to the scene image and the step buttons without WebGL', () => {
    expect(globalThis.WebGLRenderingContext).toBeUndefined()
    const { container } = render(<SetupTown steps={steps} hovered={null} onHover={vi.fn()} />)

    const image = container.querySelector('img')
    expect(image).toHaveAttribute('alt', '')
    expect(image?.getAttribute('src')).toContain('szene-giesswagen')
    expect(container.querySelector('canvas')).toBeNull()
    expect(fakeTown.created).toBe(0)

    expect(
      screen.getByRole('button', { name: 'Rathaus: Aufgabenbereich einschalten, erledigt' }),
    ).toBeInTheDocument()
    expect(
      screen.getByRole('button', { name: 'Betriebshof: Station anlegen, erledigt' }),
    ).toBeInTheDocument()
    expect(
      screen.getByRole('button', { name: 'Stellplatz: Fahrzeug anlegen, offen' }),
    ).toBeInTheDocument()
    expect(screen.getAllByRole('button')).toHaveLength(steps.length)
  })

  it('shares hover and focus of a marker with the checklist and clears only when both are gone', async () => {
    const user = userEvent.setup()
    const onHover = vi.fn()
    render(<SharedHover onHover={onHover} />)
    const vehicle = screen.getByRole('button', { name: /^Stellplatz/ })

    fireEvent.pointerEnter(vehicle)
    expect(screen.getByTestId('hovered')).toHaveTextContent('vehicle')
    expect(screen.getByRole('status')).toHaveTextContent('Stellplatz')
    expect(screen.getByRole('status')).toHaveTextContent('Offen')

    await user.click(vehicle)
    fireEvent.pointerLeave(vehicle)
    expect(screen.getByTestId('hovered')).toHaveTextContent('vehicle')

    await user.tab()
    expect(screen.getByTestId('hovered')).toHaveTextContent('sensor')
    await user.tab()
    expect(screen.getByTestId('hovered')).toHaveTextContent('none')
    expect(onHover).toHaveBeenLastCalledWith(null)
  })

  it('does not clear a step the checklist activated when the pointer leaves another marker', () => {
    const onHover = vi.fn()
    render(<SetupTown steps={steps} hovered="station" onHover={onHover} />)

    const modules = screen.getByRole('button', { name: /^Rathaus/ })
    fireEvent.pointerEnter(modules)
    fireEvent.pointerLeave(modules)

    expect(onHover).toHaveBeenCalledWith('modules')
    expect(onHover).not.toHaveBeenCalledWith(null)
  })

  it('places projected markers on the scene when WebGL is there', () => {
    withWebGl()
    const { container } = render(<SetupTown steps={steps} hovered={null} onHover={vi.fn()} />)

    expect(container.querySelector('canvas')).not.toBeNull()
    expect(container.querySelector('img')).toBeNull()
    const marker = screen.getByRole('button', { name: /^Rathaus/ })
    expect(marker.style.left).toBe('100px')
    expect(marker.style.top).toBe('80px')
  })

  it('draws one still frame and requests no animation frame under reduced motion', () => {
    withWebGl()
    reducedMotion(true)
    const frame = vi.spyOn(window, 'requestAnimationFrame')

    render(<SetupTown steps={steps} hovered={null} onHover={vi.fn()} />)

    expect(fakeTown.render).toHaveBeenCalled()
    expect(fakeTown.advance).toHaveBeenCalledWith(0, 0, expect.objectContaining({ still: true }))
    expect(frame).not.toHaveBeenCalled()
  })

  it('animates with frames when motion is allowed', () => {
    withWebGl()
    const frame = vi.spyOn(window, 'requestAnimationFrame')

    render(<SetupTown steps={steps} hovered={null} onHover={vi.fn()} />)

    expect(frame).toHaveBeenCalled()
  })

  it('disposes the scene on unmount', () => {
    withWebGl()
    const { unmount } = render(<SetupTown steps={steps} hovered={null} onHover={vi.fn()} />)
    expect(fakeTown.created).toBe(1)

    unmount()

    expect(fakeTown.dispose).toHaveBeenCalledTimes(1)
  })

  it('falls back to the image and keeps the buttons when the scene cannot start', () => {
    withWebGl()
    fakeTown.fail = true
    vi.spyOn(console, 'error').mockImplementation(() => undefined)

    const { container } = render(<SetupTown steps={steps} hovered={null} onHover={vi.fn()} />)

    expect(container.querySelector('img')).toHaveAttribute('alt', '')
    expect(screen.getAllByRole('button')).toHaveLength(steps.length)
  })
})
