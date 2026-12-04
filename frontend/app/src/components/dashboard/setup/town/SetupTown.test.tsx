import { Suspense, useState, type ReactNode } from 'react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { act, fireEvent, render, screen, waitFor } from '@testing-library/react'
import type { ModuleManifest } from '@green-ecolution/module-kit/modules/types'
import {
  probeModule,
  probeSetupStep,
  probeTown,
} from '@green-ecolution/module-kit/testing/probeManifest'
import { setupSteps, type SetupStep, type SetupStepKey } from '../setupSteps'
import type { TownSceneProps } from './TownScene'
import { SITES } from './townPlan'

const scene = vi.hoisted(() => ({
  props: undefined as TownSceneProps | undefined,
  fail: false,
}))

vi.mock('./TownScene', () => ({
  default: (props: TownSceneProps) => {
    if (scene.fail) throw new Error('Error creating WebGL context')
    scene.props = props
    return <canvas data-testid="scene" />
  },
}))

const active = vi.hoisted(() => ({ manifests: [] as ModuleManifest[] }))

vi.mock('@green-ecolution/module-kit/modules/useActiveModules', () => ({
  useActiveModules: () => ({ manifests: active.manifests, isActive: () => true }),
}))

const { default: SetupTown } = await import('./SetupTown')

const withTown = (key: string, town = probeTown) =>
  probeModule(key, { dashboard: { setupStep: { ...probeSetupStep(key), town } } })

const withoutTown = (key: string) => {
  const { town: _town, ...step } = probeSetupStep(key)
  return probeModule(key, { dashboard: { setupStep: step } })
}

const stepsFor = (manifests: ModuleManifest[]) =>
  setupSteps({
    orgId: 'org-1',
    activeModules: manifests.length,
    totals: [{ module: null, kind: 'station', count: 2 }],
    manifests,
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

const withWebGl = () => vi.stubGlobal('WebGLRenderingContext', class {})

// The parts load through `use`; outside an async act React 19 never retries the suspended render.
// The parts load through `use`; React retries that suspended render only inside an async act.
const renderTown = (ui: ReactNode) =>
  act(() => Promise.resolve(render(<Suspense fallback="loading">{ui}</Suspense>)))

function SharedHover({
  steps,
  initial = null,
  onHover,
}: {
  steps: readonly SetupStep[]
  initial?: SetupStepKey | null
  onHover?: (key: SetupStepKey | null) => void
}) {
  const [hovered, setHovered] = useState<SetupStepKey | null>(initial)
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

const marker = (name: RegExp) => screen.findByRole('button', { name })

describe('SetupTown', () => {
  beforeEach(() => {
    scene.props = undefined
    scene.fail = false
    active.manifests = [withTown('alpha')]
    reducedMotion(false)
  })

  afterEach(() => {
    vi.unstubAllGlobals()
    vi.restoreAllMocks()
  })

  it('shows the still picture and a button per place without WebGL', async () => {
    expect(globalThis.WebGLRenderingContext).toBeUndefined()
    const steps = stepsFor(active.manifests)
    const { container } = await renderTown(
      <SetupTown steps={steps} hovered={null} onHover={vi.fn()} />,
    )

    expect(await marker(/^Prüfplatz: Prüfobjekt, offen$/)).toBeInTheDocument()
    expect(container.querySelector('img')).toHaveAttribute('alt', '')
    expect(screen.queryByTestId('scene')).toBeNull()
    expect(
      screen.getByRole('button', { name: 'Betriebshof: Station anlegen, erledigt' }),
    ).toBeVisible()
    expect(
      screen.getByRole('button', { name: 'Stellplatz: Fahrzeug anlegen, offen' }),
    ).toBeVisible()
    expect(screen.getAllByRole('button')).toHaveLength(steps.length)
  })

  it('puts a marker for every place over the scene and hands the scene its modules', async () => {
    withWebGl()
    const steps = stepsFor(active.manifests)
    await renderTown(<SetupTown steps={steps} hovered={null} onHover={vi.fn()} />)

    expect(await screen.findByTestId('scene')).toBeInTheDocument()
    const markers = screen.getAllByRole('button')
    expect(markers.map((button) => button.dataset.step)).toEqual(steps.map(({ key }) => key))
    expect([...(scene.props?.markersRef.current.keys() ?? [])]).toEqual(steps.map(({ key }) => key))
    expect(scene.props?.modules).toEqual([
      expect.objectContaining({ key: 'alpha', done: false, sites: SITES }),
    ])
    expect(scene.props?.station).toBe(true)
    expect(scene.props?.vehicle).toBe(false)
  })

  it('gives a module without a place in the town no marker and no part in the scene', async () => {
    withWebGl()
    active.manifests = [withoutTown('alpha')]
    const steps = stepsFor(active.manifests)
    await renderTown(<SetupTown steps={steps} hovered={null} onHover={vi.fn()} />)

    await screen.findByTestId('scene')
    expect(screen.queryByRole('button', { name: /^Prüfplatz/ })).toBeNull()
    expect(screen.getAllByRole('button')).toHaveLength(steps.length - 1)
    expect(scene.props?.modules).toEqual([])
  })

  it('shares a marker with the checklist and names place and state in a card outside the stage', async () => {
    withWebGl()
    await renderTown(<SharedHover steps={stepsFor(active.manifests)} />)
    const vehicle = await marker(/^Stellplatz/)

    fireEvent.pointerEnter(vehicle)

    expect(screen.getByTestId('hovered')).toHaveTextContent('vehicle')
    expect(scene.props?.hovered).toBe('vehicle')
    const card = screen.getByRole('status')
    expect(card).toHaveTextContent('Stellplatz')
    expect(card).toHaveTextContent('Offen')
    expect(card.closest('.overflow-hidden')).toBeNull()
  })

  it('keeps a scene marker active while the camera moves it away, until the pointer leaves the stage', async () => {
    withWebGl()
    await renderTown(<SharedHover steps={stepsFor(active.manifests)} />)
    const vehicle = await marker(/^Stellplatz/)
    const stage = vehicle.parentElement!

    fireEvent.pointerEnter(vehicle)
    fireEvent.pointerOut(vehicle, { relatedTarget: stage })
    expect(screen.getByTestId('hovered')).toHaveTextContent('vehicle')

    fireEvent.pointerLeave(stage)
    expect(screen.getByTestId('hovered')).toHaveTextContent('none')
  })

  it('leaves a step the checklist activated alone when the pointer passes the town', async () => {
    withWebGl()
    const onHover = vi.fn()
    await renderTown(
      <SetupTown steps={stepsFor(active.manifests)} hovered="station" onHover={onHover} />,
    )
    const vehicle = await marker(/^Stellplatz/)

    fireEvent.pointerEnter(vehicle)
    fireEvent.pointerLeave(vehicle.parentElement!)

    expect(onHover).toHaveBeenCalledWith('vehicle')
    expect(onHover).not.toHaveBeenCalledWith(null)
  })

  it('clears a picture marker when pointer and focus have left it', async () => {
    const onHover = vi.fn()
    await renderTown(<SharedHover steps={stepsFor(active.manifests)} onHover={onHover} />)
    const vehicle = await marker(/^Stellplatz/)

    fireEvent.pointerEnter(vehicle)
    fireEvent.focus(vehicle)
    fireEvent.pointerLeave(vehicle)
    expect(screen.getByTestId('hovered')).toHaveTextContent('vehicle')

    fireEvent.blur(vehicle)
    expect(screen.getByTestId('hovered')).toHaveTextContent('none')
  })

  it('falls back to the picture when the scene fails on mount', async () => {
    withWebGl()
    scene.fail = true
    vi.spyOn(console, 'error').mockImplementation(() => undefined)
    const steps = stepsFor(active.manifests)
    const { container } = await renderTown(
      <SetupTown steps={steps} hovered={null} onHover={vi.fn()} />,
    )

    await waitFor(() => expect(container.querySelector('img')).toHaveAttribute('alt', ''))
    expect(screen.getAllByRole('button')).toHaveLength(steps.length)
  })

  it('falls back to the picture when the scene fails later', async () => {
    withWebGl()
    vi.spyOn(console, 'error').mockImplementation(() => undefined)
    const steps = stepsFor(active.manifests)
    const { container, rerender } = await renderTown(
      <SetupTown steps={steps} hovered={null} onHover={vi.fn()} />,
    )
    await screen.findByTestId('scene')

    scene.fail = true
    rerender(
      <Suspense fallback="loading">
        <SetupTown steps={steps} hovered="station" onHover={vi.fn()} />
      </Suspense>,
    )

    await waitFor(() => expect(container.querySelector('img')).not.toBeNull())
    expect(screen.queryByTestId('scene')).toBeNull()
  })

  it('falls back to the picture when the scene loses its context', async () => {
    withWebGl()
    const { container } = await renderTown(
      <SetupTown steps={stepsFor(active.manifests)} hovered={null} onHover={vi.fn()} />,
    )
    await screen.findByTestId('scene')

    act(() => scene.props?.onContextLost())

    expect(container.querySelector('img')).not.toBeNull()
    expect(screen.queryByTestId('scene')).toBeNull()
  })

  it('leaves out a module whose parts fail to load and keeps the others', async () => {
    withWebGl()
    const error = vi.spyOn(console, 'error').mockImplementation(() => undefined)
    const broken = { ...probeTown, load: () => Promise.reject(new Error('chunk gone')) }
    active.manifests = [withTown('alpha', broken), withTown('beta')]
    const steps = stepsFor(active.manifests)
    await renderTown(<SetupTown steps={steps} hovered={null} onHover={vi.fn()} />)

    await screen.findByTestId('scene')
    expect(screen.getAllByRole('button').map((button) => button.dataset.step)).toEqual(
      steps.map(({ key }) => key).filter((key) => key !== 'objects:alpha'),
    )
    expect(scene.props?.modules.map(({ key }) => key)).toEqual(['beta'])
    expect(error).toHaveBeenCalledWith(
      'Town parts of module alpha failed to load:',
      expect.any(Error),
    )
  })

  it('lets the scene run while motion is allowed', async () => {
    withWebGl()
    await renderTown(
      <SetupTown steps={stepsFor(active.manifests)} hovered={null} onHover={vi.fn()} />,
    )

    await screen.findByTestId('scene')
    expect(scene.props).toMatchObject({ reduced: false, running: true })
  })

  it('holds the scene still under reduced motion', async () => {
    withWebGl()
    reducedMotion(true)
    await renderTown(
      <SetupTown steps={stepsFor(active.manifests)} hovered={null} onHover={vi.fn()} />,
    )

    await screen.findByTestId('scene')
    expect(scene.props).toMatchObject({ reduced: true, running: false })
  })

  it('holds the scene still while the page is hidden', async () => {
    withWebGl()
    vi.spyOn(document, 'visibilityState', 'get').mockReturnValue('hidden')
    await renderTown(
      <SetupTown steps={stepsFor(active.manifests)} hovered={null} onHover={vi.fn()} />,
    )

    await screen.findByTestId('scene')
    expect(scene.props).toMatchObject({ reduced: false, running: false })
  })

  describe('with a message', () => {
    const message = <p>Die Station steht.</p>

    it('shows the message in place of the card of a hovered step and keeps the camera on its step', async () => {
      withWebGl()
      await renderTown(
        <SetupTown
          steps={stepsFor(active.manifests)}
          hovered="vehicle"
          onHover={vi.fn()}
          focus="station"
          message={message}
        />,
      )

      await screen.findByTestId('scene')
      const status = screen.getByRole('status')
      expect(status).toHaveTextContent('Die Station steht.')
      expect(status).not.toHaveTextContent('Stellplatz')
      expect(status).toHaveClass('sm:absolute')
      expect(scene.props?.focus).toBe('station')
    })

    it('lets the message flow below the stage when its step has no place', async () => {
      withWebGl()
      active.manifests = [withoutTown('alpha')]
      await renderTown(
        <SetupTown
          steps={stepsFor(active.manifests)}
          hovered={null}
          onHover={vi.fn()}
          focus="objects:alpha"
          message={message}
        />,
      )

      await screen.findByTestId('scene')
      expect(screen.getByRole('status')).not.toHaveClass('sm:absolute')
    })

    it('shows the message below the still picture', async () => {
      await renderTown(
        <SetupTown
          steps={stepsFor(active.manifests)}
          hovered="vehicle"
          onHover={vi.fn()}
          focus="station"
          message={message}
        />,
      )

      expect(await screen.findByRole('status')).toHaveTextContent('Die Station steht.')
    })
  })

  it('reports itself ready once the still picture stands', async () => {
    const onReady = vi.fn()
    await renderTown(
      <SetupTown
        steps={stepsFor(active.manifests)}
        hovered={null}
        onHover={vi.fn()}
        onReady={onReady}
      />,
    )

    expect(onReady).toHaveBeenCalled()
  })

  it('leaves the ready report to the scene, which gives it after its first frame', async () => {
    withWebGl()
    const onReady = vi.fn()
    await renderTown(
      <SetupTown
        steps={stepsFor(active.manifests)}
        hovered={null}
        onHover={vi.fn()}
        onReady={onReady}
      />,
    )

    await screen.findByTestId('scene')
    expect(onReady).not.toHaveBeenCalled()
    act(() => scene.props?.onReady?.())
    expect(onReady).toHaveBeenCalled()
  })
})
