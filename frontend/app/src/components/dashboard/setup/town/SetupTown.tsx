import { useEffect, useRef, useState, useSyncExternalStore, type PointerEvent } from 'react'
import { useTranslation } from 'react-i18next'
import { Check } from 'lucide-react'
import { Badge, cn } from '@green-ecolution/ui'
import { SectionBoundary } from '@/components/dashboard/SectionBoundary'
import type { SetupStep, SetupStepKey } from '../setupSteps'
import { createTown, type ScreenPoint, type Town, type TownFrame } from './buildTown'
import { townColors } from './palette'
import { placeCard } from './placeCard'
import { townAreaKeyOf, townAreaKeys, townAreas, type TownAreaKey } from './townAreas'
import TownPicture from './TownPicture'

interface SetupTownProps {
  steps: readonly SetupStep[]
  /** The step active in the checklist or the town; shared so both highlight it. */
  hovered: SetupStepKey | null
  onHover: (key: SetupStepKey | null) => void
}

interface Layout {
  points: Record<TownAreaKey, ScreenPoint>
  width: number
  height: number
}

const REDUCED_MOTION = '(prefers-reduced-motion: reduce)'

const subscribeReducedMotion = (onChange: () => void) => {
  const query = window.matchMedia(REDUCED_MOTION)
  query.addEventListener('change', onChange)
  return () => query.removeEventListener('change', onChange)
}
const prefersReducedMotion = () => window.matchMedia(REDUCED_MOTION).matches

const subscribeVisibility = (onChange: () => void) => {
  document.addEventListener('visibilitychange', onChange)
  return () => document.removeEventListener('visibilitychange', onChange)
}
const documentVisible = () => document.visibilityState !== 'hidden'

interface TownMarkerProps {
  step: SetupStep
  number: number
  active: boolean
  withPlace?: boolean
  position?: ScreenPoint
  onActiveChange: (active: boolean) => void
}

const TownMarker = ({
  step,
  number,
  active,
  withPlace,
  position,
  onActiveChange,
}: TownMarkerProps) => {
  const { t, i18n } = useTranslation('dashboard')
  const [hovered, setHovered] = useState(false)
  const [focused, setFocused] = useState(false)
  const engage = (nextHovered: boolean, nextFocused: boolean) => {
    setHovered(nextHovered)
    setFocused(nextFocused)
    onActiveChange(nextHovered || nextFocused)
  }
  const place = i18n.t(townAreas[townAreaKeyOf(step.key)].placeKey)
  const label = t('setup.town.marker', {
    place,
    title: i18n.t(step.titleKey),
    state: step.done ? t('setup.town.stateDone') : t('setup.town.stateOpen'),
  })
  return (
    <button
      type="button"
      aria-label={label}
      onPointerEnter={() => engage(true, focused)}
      onPointerLeave={() => engage(false, focused)}
      onFocus={() => engage(hovered, true)}
      onBlur={() => engage(hovered, false)}
      onClick={() => onActiveChange(true)}
      style={position && { left: `${position[0]}px`, top: `${position[1]}px` }}
      className={cn(
        'group inline-flex min-h-11 min-w-11 items-center justify-center gap-2 rounded-full focus-visible:outline-none',
        position && 'absolute -translate-x-1/2 -translate-y-full',
        withPlace &&
          'border border-dark-100 bg-white py-1.5 pr-4 pl-1.5 text-sm font-semibold text-dark',
        withPlace && active && 'border-green-dark bg-green-dark-50',
      )}
    >
      <span
        className={cn(
          'inline-flex size-8 shrink-0 items-center justify-center rounded-full border-2 text-sm font-bold shadow-sm transition-shadow duration-quick motion-reduce:transition-none',
          'group-focus-visible:ring-2 group-focus-visible:ring-ring group-focus-visible:ring-offset-2',
          step.done
            ? 'border-green-dark bg-green-dark text-white'
            : 'border-dark-300 bg-white text-dark-700',
          active && 'ring-4 ring-green-light/60',
        )}
      >
        {step.done ? <Check aria-hidden className="size-4" /> : <span aria-hidden>{number}</span>}
      </span>
      {withPlace && <span aria-hidden>{place}</span>}
    </button>
  )
}

const TownCard = ({ step }: { step: SetupStep }) => {
  const { t, i18n } = useTranslation('dashboard')
  const area = townAreas[townAreaKeyOf(step.key)]
  return (
    <div className="flex flex-col gap-1.5 rounded-xl border border-dark-100 bg-white px-4 py-3.5 shadow-cards">
      <div className="flex items-center justify-between gap-2">
        <span className="text-sm font-bold text-dark">{i18n.t(area.placeKey)}</span>
        <Badge variant={step.done ? 'outline-green-dark' : 'outline-dark'}>
          {step.done ? t('setup.done') : t('setup.open')}
        </Badge>
      </div>
      <span className="text-sm leading-snug text-dark-700">{i18n.t(area.textKey)}</span>
    </div>
  )
}

type Engage = (key: SetupStepKey, active: boolean) => void

/** Leaving a marker or area clears the shared step only if the town set it, not a checklist row. */
const sharedEngage =
  (hovered: SetupStepKey | null, onHover: (key: SetupStepKey | null) => void): Engage =>
  (key, active) => {
    if (active) onHover(key)
    else if (hovered === key) onHover(null)
  }

interface TownMarkersProps {
  steps: readonly SetupStep[]
  hovered: SetupStepKey | null
  engage: Engage
  points?: Record<TownAreaKey, ScreenPoint>
}

const TownMarkers = ({ steps, hovered, engage, points }: TownMarkersProps) =>
  steps.map((step, index) => (
    <TownMarker
      key={step.key}
      step={step}
      number={index + 1}
      active={hovered === step.key}
      withPlace={!points}
      position={points?.[townAreaKeyOf(step.key)]}
      onActiveChange={(active) => engage(step.key, active)}
    />
  ))

const PictureTown = ({ steps, hovered, onHover }: SetupTownProps) => {
  const activeStep = steps.find(({ key }) => key === hovered)
  return (
    <div className="flex flex-col gap-4">
      <TownPicture />
      <div className="flex flex-wrap gap-2">
        <TownMarkers steps={steps} hovered={hovered} engage={sharedEngage(hovered, onHover)} />
      </div>
      <div role="status">{activeStep && <TownCard step={activeStep} />}</div>
    </div>
  )
}

const SceneTown = ({ steps, hovered, onHover }: SetupTownProps) => {
  const { t } = useTranslation('dashboard')
  const reduced = useSyncExternalStore(subscribeReducedMotion, prefersReducedMotion)
  const visible = useSyncExternalStore(subscribeVisibility, documentVisible)
  const [layout, setLayout] = useState<Layout | null>(null)
  const stageRef = useRef<HTMLDivElement>(null)
  const canvasRef = useRef<HTMLCanvasElement>(null)
  const townRef = useRef<Town | null>(null)
  const pickedRef = useRef<SetupStepKey | null>(null)
  const clockRef = useRef(0)

  const done = Object.fromEntries(
    townAreaKeys.map((key) => {
      const inArea = steps.filter((step) => townAreaKeyOf(step.key) === key)
      return [key, inArea.length > 0 && inArea.every((step) => step.done)]
    }),
  ) as Record<TownAreaKey, boolean>
  const hoveredArea = hovered && townAreaKeyOf(hovered)
  const frameRef = useRef<TownFrame>({ done, hovered: hoveredArea, still: reduced })
  useEffect(() => {
    frameRef.current = { done, hovered: hoveredArea, still: reduced }
  })

  useEffect(() => {
    const stage = stageRef.current
    const canvas = canvasRef.current
    if (!stage || !canvas) return
    // Throws without a usable WebGL context; the boundary around this component takes over.
    const town = createTown(canvas, window.devicePixelRatio || 1)
    townRef.current = town
    // The observer reports the first size right after observe().
    const observer = new ResizeObserver(() => {
      const width = stage.clientWidth
      const height = stage.clientHeight
      const points = town.resize(width, height)
      if (!points) return
      setLayout({ points, width, height })
      // The loop's own clock, so a resize does not reset the rings mid-pulse.
      town.advance(0, clockRef.current, frameRef.current)
      town.render()
    })
    observer.observe(stage)
    return () => {
      observer.disconnect()
      townRef.current = null
      town.dispose()
      // StrictMode remounts on the same, still attached canvas; a lost context could not be reused there.
      if (!canvas.isConnected) town.loseContext()
    }
  }, [])

  useEffect(() => {
    const town = townRef.current
    if (!town || reduced || !visible) return
    let frame = 0
    let last = performance.now()
    const tick = (now: number) => {
      const dt = Math.min(0.05, (now - last) / 1000)
      last = now
      clockRef.current = now / 1000
      town.advance(dt, clockRef.current, { ...frameRef.current, still: false })
      town.render()
      frame = requestAnimationFrame(tick)
    }
    frame = requestAnimationFrame(tick)
    return () => cancelAnimationFrame(frame)
  }, [reduced, visible])

  useEffect(() => {
    const town = townRef.current
    if (!town || !reduced) return
    town.advance(0, 0, { done, hovered: hoveredArea, still: true })
    town.render()
  }, [reduced, done, hoveredArea])

  const engage = sharedEngage(hovered, onHover)
  const pickArea = (area: TownAreaKey | null) => {
    const key = steps.find((step) => townAreaKeyOf(step.key) === area)?.key ?? null
    const previous = pickedRef.current
    if (key === previous) return
    pickedRef.current = key
    if (previous) engage(previous, false)
    if (key) engage(key, true)
  }
  const onPointerMove = (event: PointerEvent<HTMLDivElement>) => {
    const town = townRef.current
    if (!town) return
    if (event.target !== canvasRef.current) {
      pickedRef.current = null
      return
    }
    const rect = event.currentTarget.getBoundingClientRect()
    pickArea(
      town.pick(
        ((event.clientX - rect.left) / rect.width) * 2 - 1,
        -((event.clientY - rect.top) / rect.height) * 2 + 1,
      ),
    )
  }

  const activeStep = steps.find(({ key }) => key === hovered)
  const card =
    activeStep && layout && placeCard(layout.points[townAreaKeyOf(activeStep.key)], layout)
  // Below `sm` the card follows the stage in the flow: a phone stage is too low to hold it.
  return (
    <div className="relative lg:h-full lg:min-h-[560px]">
      <div
        ref={stageRef}
        onPointerMove={onPointerMove}
        onPointerLeave={() => pickArea(null)}
        className="relative aspect-[4/3] w-full overflow-hidden rounded-2xl lg:aspect-auto lg:h-full lg:min-h-[560px]"
        style={{ background: townColors.stage }}
      >
        <canvas ref={canvasRef} aria-hidden className="absolute inset-0 block size-full" />
        {layout && (
          <TownMarkers steps={steps} hovered={hovered} engage={engage} points={layout.points} />
        )}
        <p className="pointer-events-none absolute bottom-3 left-4 m-0 hidden text-xs text-dark-600 sm:block">
          {t('setup.town.hint')}
        </p>
      </div>
      <div
        role="status"
        className="pointer-events-none mt-3 empty:mt-0 sm:absolute sm:mt-0 sm:w-[260px] sm:max-w-[calc(100%-24px)]"
        style={card ?? undefined}
      >
        {card && activeStep && <TownCard step={activeStep} />}
      </div>
    </div>
  )
}

/**
 * Each setup step is an area of a small town that is built as the steps get done.
 * Without WebGL, or when the scene fails, the still picture with the step buttons stands in.
 */
const SetupTown = (props: SetupTownProps) =>
  typeof WebGLRenderingContext === 'undefined' ? (
    <PictureTown {...props} />
  ) : (
    <SectionBoundary fallback={<PictureTown {...props} />}>
      <SceneTown {...props} />
    </SectionBoundary>
  )

export default SetupTown
