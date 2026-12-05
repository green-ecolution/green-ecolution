import { Suspense, useEffect, useRef, useState, type ReactNode } from 'react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { act, fireEvent, render, screen, waitFor } from '@testing-library/react'
import type { ModuleManifest } from '@green-ecolution/module-kit/modules/types'
import {
  probeModule,
  probeSetupStep,
  probeTown,
  probeTownOf,
} from '@green-ecolution/module-kit/testing/probeManifest'
import { SetupPointerContext } from '../setupPointer'
import { setupSteps, type SetupStep, type SetupStepKey } from '../setupSteps'
import { placeMarker } from './markerPlacement'
import { townDressing } from './dressing'
import { baysOf } from './parking'
import type { TownSceneProps } from './TownScene'
import { dealGround, turnsOf } from './sites'
import { blocks, parkingBays, PLOTS, scenery } from './townPlan'

const scene = vi.hoisted(() => ({
  props: undefined as TownSceneProps | undefined,
  fail: false,
  /** The scene has drawn a frame and put the markers on their places. */
  places: true,
}))

vi.mock('./TownScene', () => ({
  default: function SceneStub(props: TownSceneProps) {
    if (scene.fail) throw new Error('Error creating WebGL context')
    scene.props = props
    useEffect(() => {
      if (scene.places) props.markersRef.current.forEach((node) => placeMarker(node, 10, 10))
    })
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
    scene.places = true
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
      expect.objectContaining({
        key: 'alpha',
        done: false,
        ...dealGround([{ key: 'alpha', place: 'kerb' }]).alpha,
      }),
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

  it('keeps a scene marker that has the keyboard focus active when the pointer leaves the stage', async () => {
    withWebGl()
    await renderTown(<SharedHover steps={stepsFor(active.manifests)} />)
    const vehicle = await marker(/^Stellplatz/)

    fireEvent.pointerEnter(vehicle)
    act(() => vehicle.focus())
    fireEvent.pointerLeave(vehicle)
    fireEvent.pointerLeave(vehicle.parentElement!)
    expect(screen.getByTestId('hovered')).toHaveTextContent('vehicle')

    act(() => vehicle.blur())
    expect(screen.getByTestId('hovered')).toHaveTextContent('none')
  })

  it('shares the step of a focused scene marker with the checklist', async () => {
    withWebGl()
    await renderTown(<SharedHover steps={stepsFor(active.manifests)} />)
    const station = await marker(/^Betriebshof/)

    act(() => station.focus())

    expect(screen.getByTestId('hovered')).toHaveTextContent('station')
    expect(scene.props?.hovered).toBe('station')
    expect(screen.getByRole('status')).toHaveTextContent('Betriebshof')
  })

  it('keeps scene markers out of the tab order and the accessibility tree until they are placed', async () => {
    withWebGl()
    scene.places = false
    const steps = stepsFor(active.manifests)
    await renderTown(<SetupTown steps={steps} hovered={null} onHover={vi.fn()} />)

    await screen.findByTestId('scene')
    expect(screen.queryAllByRole('button')).toHaveLength(0)
    const hidden = screen.getAllByRole('button', { hidden: true })
    expect(hidden).toHaveLength(steps.length)
    for (const button of hidden) expect(button).not.toBeVisible()

    act(() => scene.props?.markersRef.current.forEach((node) => placeMarker(node, 5, 5)))
    expect(screen.getAllByRole('button')).toHaveLength(steps.length)
  })

  it('names the real state on the markers while the scene holds a piece back', async () => {
    withWebGl()
    const steps = stepsFor(active.manifests)
    const held = steps.map((step) => (step.key === 'station' ? { ...step, done: false } : step))
    await renderTown(
      <SetupTown steps={steps} sceneSteps={held} hovered="station" onHover={vi.fn()} />,
    )

    await screen.findByTestId('scene')
    expect(
      screen.getByRole('button', { name: 'Betriebshof: Station anlegen, erledigt' }),
    ).toBeInTheDocument()
    expect(screen.getByRole('status')).toHaveTextContent('Erledigt')
    expect(scene.props?.station).toBe(false)
  })

  it('hands the scene the pointer of the setup card it sits in', async () => {
    withWebGl()
    function InSetup() {
      const pointerInside = useRef(false)
      return (
        <SetupPointerContext value={pointerInside}>
          <SetupTown steps={stepsFor(active.manifests)} hovered={null} onHover={vi.fn()} />
        </SetupPointerContext>
      )
    }
    await renderTown(<InSetup />)
    await screen.findByTestId('scene')
    const handed = scene.props!.pointerInside

    fireEvent.pointerEnter(screen.getByTestId('scene').parentElement!)
    expect(handed.current).toBe(false)
  })

  it('tracks the pointer over the stage outside a setup card', async () => {
    withWebGl()
    await renderTown(
      <SetupTown steps={stepsFor(active.manifests)} hovered={null} onHover={vi.fn()} />,
    )
    const stage = (await screen.findByTestId('scene')).parentElement!

    fireEvent.pointerEnter(stage)
    expect(scene.props?.pointerInside.current).toBe(true)
    fireEvent.pointerLeave(stage)
    expect(scene.props?.pointerInside.current).toBe(false)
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

  it('mounts a module without a vehicle, with neither bay nor turn', async () => {
    withWebGl()
    active.manifests = [
      withTown('alpha', probeTownOf('kerb', { vehicle: false })),
      withTown('beta'),
    ]
    const steps = stepsFor(active.manifests).map((step) =>
      step.module === undefined ? step : { ...step, done: true },
    )
    await renderTown(<SetupTown steps={steps} hovered={null} onHover={vi.fn()} />)

    await screen.findByTestId('scene')
    const modules = scene.props?.modules ?? []
    expect(modules.map(({ key }) => key)).toEqual(['alpha', 'beta'])
    expect(Object.keys(modules[0].parts)).toEqual(['Objects'])
    expect(baysOf(modules)).toEqual({ beta: parkingBays[0] })
    expect(turnsOf(modules, true).map(({ module }) => module)).toEqual(['beta'])
  })

  it('stands the vehicle marker at the first bay in use, which moves once vehicles live in the hall', async () => {
    withWebGl()
    const gate = [0, -24]
    for (const [keys, bay] of [
      [['alpha', 'beta', 'gamma'], parkingBays[0]],
      [['alpha', 'beta', 'gamma', 'delta'], parkingBays[1]],
    ] as const) {
      active.manifests = keys.map((key) => withTown(key))
      const { unmount } = await renderTown(
        <SetupTown steps={stepsFor(active.manifests)} hovered={null} onHover={vi.fn()} />,
      )
      await screen.findByTestId('scene')
      await waitFor(() => expect(scene.props?.modules).toHaveLength(keys.length))
      const anchor = scene.props?.places.vehicle?.anchor
      expect([anchor?.[0], anchor?.[2]]).toEqual([
        (gate[0] + bay.at[0]) / 2,
        (gate[1] + bay.at[1]) / 2,
      ])
      unmount()
    }
  })

  it('hands the scene the plot of a plot module, which takes it from the scenery', async () => {
    withWebGl()
    active.manifests = [withTown('alpha', probeTownOf('plot'))]
    await renderTown(
      <SetupTown steps={stepsFor(active.manifests)} hovered={null} onHover={vi.fn()} />,
    )

    await screen.findByTestId('scene')
    expect(scene.props?.modules.map(({ plot }) => plot)).toEqual([PLOTS[0]])
    expect(townDressing(scene.props?.modules ?? []).pads).toEqual([PLOTS[0]])
  })

  it('leaves the plot of a plot module whose parts fail to load to the scenery', async () => {
    withWebGl()
    vi.spyOn(console, 'error').mockImplementation(() => undefined)
    const broken = { ...probeTownOf('plot'), load: () => Promise.reject(new Error('chunk gone')) }
    active.manifests = [withTown('alpha', broken)]
    await renderTown(
      <SetupTown steps={stepsFor(active.manifests)} hovered={null} onHover={vi.fn()} />,
    )

    await screen.findByTestId('scene')
    expect(scene.props?.modules).toEqual([])
    expect(townDressing(scene.props?.modules ?? [])).toEqual({ blocks, scenery, pads: [] })
  })

  it('keeps the step of a module that found no ground but leaves it out of the scene', async () => {
    withWebGl()
    const keys = Array.from({ length: PLOTS.length + 1 }, (_, index) => `plot${index}`)
    active.manifests = keys.map((key) => withTown(key, probeTownOf('plot')))
    const steps = stepsFor(active.manifests)
    await renderTown(<SetupTown steps={steps} hovered={null} onHover={vi.fn()} />)

    await screen.findByTestId('scene')
    const surplus = keys[PLOTS.length]
    expect(steps.some(({ module }) => module === surplus)).toBe(true)
    expect(scene.props?.modules.map(({ key }) => key)).toEqual(keys.slice(0, PLOTS.length))
    expect(scene.props?.places[`objects:${surplus}`]).toBeUndefined()
    expect(screen.getAllByRole('button')).toHaveLength(steps.length - 1)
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

  it('holds the scene still while the town is scrolled out of view', async () => {
    withWebGl()
    vi.stubGlobal(
      'IntersectionObserver',
      class {
        report: IntersectionObserverCallback
        constructor(report: IntersectionObserverCallback) {
          this.report = report
        }
        observe() {
          this.report(
            [{ isIntersecting: false } as IntersectionObserverEntry],
            this as unknown as IntersectionObserver,
          )
        }
        disconnect = vi.fn()
      },
    )
    await renderTown(
      <SetupTown steps={stepsFor(active.manifests)} hovered={null} onHover={vi.fn()} />,
    )

    await screen.findByTestId('scene')
    await waitFor(() => expect(scene.props).toMatchObject({ reduced: false, running: false }))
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
