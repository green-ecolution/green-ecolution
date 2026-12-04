import {
  lazy,
  Suspense,
  use,
  useEffect,
  useRef,
  useState,
  useSyncExternalStore,
  type ReactNode,
  type RefObject,
} from 'react'
import { useTranslation } from 'react-i18next'
import { Check } from 'lucide-react'
import { Badge, cn } from '@green-ecolution/ui'
import { townColors } from '@green-ecolution/module-kit/components/town/palette'
import type { ModuleManifest } from '@green-ecolution/module-kit/modules/types'
import { useActiveModules } from '@green-ecolution/module-kit/modules/useActiveModules'
import { SectionBoundary } from '@/components/dashboard/SectionBoundary'
import { SetupPointerContext } from '../setupPointer'
import type { SetupStep, SetupStepKey } from '../setupSteps'
import { useReducedMotion } from '../useReducedMotion'
import TownPicture from './TownPicture'
import { townModules, townPlaces, townSites, type TownPlace } from './townPlaces'
import { useTownParts } from './useTownParts'

const TownScene = lazy(() => import('./TownScene'))

export interface SetupTownProps {
  /** The steps as they are; markers and cards tell these. */
  steps: readonly SetupStep[]
  /** The steps as the scene builds them: a piece held back for its celebration stands open here. */
  sceneSteps?: readonly SetupStep[]
  /** The step active in the checklist or the town; shared so both highlight it. */
  hovered: SetupStepKey | null
  onHover: (key: SetupStepKey | null) => void
  /** Step the camera stays on, for a celebration or an announcement. */
  focus?: SetupStepKey | null
  /** Card about `focus`, shown at its marker in place of the card of the hovered step. */
  message?: ReactNode
  finale?: boolean
  /** Once the town shows the steps as handed in; a scene reports after its first frame. */
  onReady?: () => void
}

type Places = Partial<Record<SetupStepKey, TownPlace>>

const subscribeVisibility = (onChange: () => void) => {
  document.addEventListener('visibilitychange', onChange)
  return () => document.removeEventListener('visibilitychange', onChange)
}
const documentVisible = () => document.visibilityState !== 'hidden'

/** Without an observer the town counts as on screen. */
function useOnScreen(target: RefObject<HTMLElement | null>): boolean {
  const [onScreen, setOnScreen] = useState(true)
  useEffect(() => {
    const node = target.current
    if (!node || typeof IntersectionObserver === 'undefined') return
    const observer = new IntersectionObserver(([entry]) => setOnScreen(entry.isIntersecting))
    observer.observe(node)
    return () => observer.disconnect()
  }, [target])
  return onScreen
}

interface TownMarkerProps {
  step: SetupStep
  place: TownPlace
  number: number
  active: boolean
  /** Placed on the scene, which moves it every frame through `sceneRef`; otherwise a button in a row. */
  onScene: boolean
  sceneRef?: (node: HTMLButtonElement | null) => void
  onActiveChange: (active: boolean) => void
}

const TownMarker = ({
  step,
  place,
  number,
  active,
  onScene,
  sceneRef,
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
  const placeName = i18n.t(place.placeKey)
  const label = t('setup.town.marker', {
    place: placeName,
    title: i18n.t(step.titleKey),
    state: step.done ? t('setup.town.stateDone') : t('setup.town.stateOpen'),
  })
  return (
    <button
      ref={sceneRef}
      type="button"
      data-step={step.key}
      // Out of the tab order and the accessibility tree until the scene puts it on its place.
      style={onScene ? { visibility: 'hidden' } : undefined}
      aria-label={label}
      onPointerEnter={() => engage(true, focused)}
      // The camera moves a scene marker out from under a resting pointer; the stage lets go instead.
      onPointerLeave={() => (onScene ? setHovered(false) : engage(false, focused))}
      onFocus={() => engage(hovered, true)}
      onBlur={() => engage(hovered, false)}
      onClick={() => onActiveChange(true)}
      className={cn(
        'group inline-flex min-h-11 min-w-11 items-center justify-center gap-2 rounded-full focus-visible:outline-none',
        // Hidden until the scene has put it on its place.
        onScene &&
          'absolute left-0 top-0 opacity-0 data-[placed=true]:opacity-100 data-[placed=true]:transition-opacity data-[placed=true]:duration-quick motion-reduce:transition-none',
        !onScene &&
          'border border-dark-100 bg-white py-1.5 pr-4 pl-1.5 text-sm font-semibold text-dark',
        !onScene && active && 'border-green-dark bg-green-dark-50',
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
      {!onScene && <span aria-hidden>{placeName}</span>}
    </button>
  )
}

const TownCard = ({ step, place }: { step: SetupStep; place: TownPlace }) => {
  const { t, i18n } = useTranslation('dashboard')
  return (
    <div className="flex flex-col gap-1.5 rounded-xl border border-dark-100 bg-white px-4 py-3.5 shadow-cards">
      <div className="flex items-center justify-between gap-2">
        <span className="text-sm font-bold text-dark">{i18n.t(place.placeKey)}</span>
        <Badge variant={step.done ? 'outline-green-dark' : 'outline-dark'}>
          {step.done ? t('setup.done') : t('setup.open')}
        </Badge>
      </div>
      <span className="text-sm leading-snug text-dark-700">{i18n.t(place.textKey)}</span>
    </div>
  )
}

type Engage = (key: SetupStepKey, active: boolean) => void

/** Leaving a marker clears the shared step only if the town set it, not a checklist row. */
const sharedEngage =
  (hovered: SetupStepKey | null, onHover: (key: SetupStepKey | null) => void): Engage =>
  (key, active) => {
    if (active) onHover(key)
    else if (hovered === key) onHover(null)
  }

interface TownMarkersProps {
  steps: readonly SetupStep[]
  places: Places
  hovered: SetupStepKey | null
  engage: Engage
  markers?: RefObject<Map<SetupStepKey, HTMLElement>>
}

const TownMarkers = ({ steps, places, hovered, engage, markers }: TownMarkersProps) =>
  steps.map((step, index) => {
    const place = places[step.key]
    if (!place) return null
    return (
      <TownMarker
        key={step.key}
        step={step}
        place={place}
        number={index + 1}
        active={hovered === step.key}
        onScene={markers !== undefined}
        sceneRef={
          markers &&
          ((node) => {
            if (node) markers.current.set(step.key, node)
            else markers.current.delete(step.key)
          })
        }
        onActiveChange={(active) => engage(step.key, active)}
      />
    )
  })

interface PictureTownProps extends SetupTownProps {
  places: Places
}

const PictureTown = ({ steps, places, hovered, onHover, message, onReady }: PictureTownProps) => {
  const activeStep = steps.find(({ key }) => key === hovered)
  const activePlace = activeStep && places[activeStep.key]
  useEffect(() => onReady?.(), [onReady])
  return (
    <div className="flex flex-col gap-4">
      <TownPicture />
      <div className="flex flex-wrap gap-2">
        <TownMarkers
          steps={steps}
          places={places}
          hovered={hovered}
          engage={sharedEngage(hovered, onHover)}
        />
      </div>
      <div role="status">
        {message ??
          (activeStep && activePlace && <TownCard step={activeStep} place={activePlace} />)}
      </div>
    </div>
  )
}

interface SceneTownProps extends SetupTownProps {
  manifests: readonly ModuleManifest[]
  onContextLost: () => void
}

const SceneTown = ({
  steps,
  sceneSteps = steps,
  hovered,
  onHover,
  focus = null,
  message,
  finale = false,
  onReady,
  manifests,
  onContextLost,
}: SceneTownProps) => {
  const { t } = useTranslation('dashboard')
  const parts = useTownParts(manifests)
  const reduced = useReducedMotion()
  const visible = useSyncExternalStore(subscribeVisibility, documentVisible)
  const stageRef = useRef<HTMLDivElement>(null)
  const onScreen = useOnScreen(stageRef)
  const markers = useRef(new Map<SetupStepKey, HTMLElement>())
  const card = useRef<HTMLDivElement>(null)
  // The setup card around the town tracks the pointer over all of it; alone the stage tracks its own.
  const setupPointer = use(SetupPointerContext)
  const stagePointer = useRef(false)
  const pointerStep = useRef<SetupStepKey | null>(null)

  // A module whose parts failed to load keeps its step in the list, but no place in the town.
  const usable = manifests.filter(({ key, dashboard }) => !dashboard?.setupStep?.town || parts[key])
  // Markers stand where the scene shows their piece, so their places follow the scene's steps.
  const places = townPlaces(sceneSteps, usable)
  const sites = townSites(sceneSteps, usable)
  const doneOf = (key: SetupStepKey) => sceneSteps.find((step) => step.key === key)?.done ?? false
  const modules = townModules(sceneSteps, usable).map(({ key }) => ({
    key,
    sites: sites[key],
    parts: parts[key],
    done: sceneSteps.some((step) => step.module === key && step.done),
  }))

  const activeStep = steps.find(({ key }) => key === hovered)
  const activePlace = activeStep && places[activeStep.key]
  // A message whose step has no place cannot follow a marker; it stays below the stage.
  const floating = !message || (focus !== null && places[focus] !== undefined)
  // Below `sm` the card follows the stage in the flow: a phone stage is too low to hold it.
  return (
    <div className="relative lg:h-full lg:min-h-[560px]">
      <div
        ref={stageRef}
        onPointerEnter={() => {
          stagePointer.current = true
        }}
        onPointerOver={(event) => {
          const marker = (event.target as Element).closest('[data-step]')
          if (marker) pointerStep.current = marker.getAttribute('data-step') as SetupStepKey
        }}
        onPointerLeave={() => {
          stagePointer.current = false
          const left = pointerStep.current
          pointerStep.current = null
          // A marker that also has the keyboard focus stays active until it loses that.
          const focused = left !== null && markers.current.get(left) === document.activeElement
          if (left !== null && left === hovered && !focused) onHover(null)
        }}
        className="relative aspect-[4/3] w-full overflow-hidden rounded-2xl lg:aspect-auto lg:h-full lg:min-h-[560px]"
        style={{ background: townColors.stage }}
      >
        <Suspense fallback={null}>
          <TownScene
            modules={modules}
            station={doneOf('station')}
            vehicle={doneOf('vehicle')}
            sensor={doneOf('sensor')}
            places={places}
            hovered={hovered}
            focus={focus}
            finale={finale}
            reduced={reduced}
            running={visible && onScreen && !reduced}
            pointerInside={setupPointer ?? stagePointer}
            markersRef={markers}
            cardRef={card}
            onReady={onReady}
            onContextLost={onContextLost}
          />
        </Suspense>
        <TownMarkers
          steps={steps}
          places={places}
          hovered={hovered}
          engage={sharedEngage(hovered, onHover)}
          markers={markers}
        />
        <p
          className="pointer-events-none absolute bottom-3 left-3 m-0 hidden rounded-md px-1.5 py-0.5 text-xs text-dark-600 sm:block"
          style={{ background: townColors.stage }}
        >
          {t('setup.town.hint')}
        </p>
      </div>
      <div
        ref={card}
        role="status"
        className={cn(
          'mt-3 empty:mt-0',
          floating && 'sm:absolute sm:mt-0 sm:max-w-[calc(100%-24px)]',
          message ? 'sm:w-[300px]' : 'pointer-events-none sm:w-[260px]',
        )}
      >
        {message ??
          (activeStep && activePlace && <TownCard step={activeStep} place={activePlace} />)}
      </div>
    </div>
  )
}

/**
 * Each setup step has its place in a small town that is built as the steps get done.
 * Without WebGL, or when the scene fails or loses its context, the still picture with
 * the step buttons stands in.
 */
const SetupTown = (props: SetupTownProps) => {
  const { manifests } = useActiveModules()
  const [contextLost, setContextLost] = useState(false)
  const picture = <PictureTown {...props} places={townPlaces(props.steps, manifests)} />
  if (typeof WebGLRenderingContext === 'undefined' || contextLost) return picture
  return (
    <SectionBoundary fallback={picture}>
      <SceneTown {...props} manifests={manifests} onContextLost={() => setContextLost(true)} />
    </SectionBoundary>
  )
}

export default SetupTown
