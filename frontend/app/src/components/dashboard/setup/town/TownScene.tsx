import { Canvas, useFrame, useThree } from '@react-three/fiber'
import { useEffect, useRef, type ComponentType, type RefObject } from 'react'
import { DoubleSide, Vector3, type Group, type Mesh, type MeshBasicMaterial } from 'three'
import { damp } from '@green-ecolution/module-kit/components/town/damp'
import { easeOut } from '@green-ecolution/module-kit/components/town/growth'
import { townColors } from '@green-ecolution/module-kit/components/town/palette'
import { pathLength } from '@green-ecolution/module-kit/components/town/path'
import { SignalRings } from '@green-ecolution/module-kit/components/town/SignalRings'
import type {
  TownLine,
  TownModuleParts,
  TownModuleState,
  TownPlot,
  TownSite,
  TownTruckProps,
} from '@green-ecolution/module-kit/components/town/types'
import { WHEEL_RADIUS } from '@green-ecolution/module-kit/components/town/VehicleBase'
import { SectionBoundary } from '@/components/dashboard/SectionBoundary'
import type { SetupStepKey } from '../setupSteps'
import { cameraGoal, overviewZoom, WORK_ZOOM, type Shot } from './camera'
import {
  cycleSeconds,
  firstDepartures,
  siteDue,
  tourFrame,
  type TourFrame,
  type Turn,
} from './choreography'
import { placeMarker } from './markerPlacement'
import { truckPose } from './parking'
import { CARD_WIDTH, placeCard } from './placeCard'
import { shotFor, turnsOf, type TourModule } from './sites'
import {
  groundGeometry,
  hallGeometry,
  plotMarksGeometry,
  shadowGeometry,
  townGeometry,
} from './townGeometry'
import type { TownPlace } from './townPlaces'
import { gatewayAt, parkingBays, roadHeight, shots, tourPath, townBox } from './townPlan'

export interface TownSceneModule extends TourModule {
  plot: TownPlot | null
  line: TownLine | null
  parts: TownModuleParts
}

export interface TownSceneProps {
  modules: readonly TownSceneModule[]
  station: boolean
  vehicle: boolean
  sensor: boolean
  places: Partial<Record<SetupStepKey, TownPlace>>
  hovered: SetupStepKey | null
  focus: SetupStepKey | null
  /** Reduced motion: every piece shows its end state and the camera cuts. */
  reduced: boolean
  /** Draw every frame; otherwise only when something changed. */
  running: boolean
  pointerInside: RefObject<boolean>
  markersRef: RefObject<Map<SetupStepKey, HTMLElement>>
  cardRef: RefObject<HTMLElement | null>
  /** Called once, after the first frame has drawn the steps as handed in. */
  onReady?: () => void
  onContextLost: () => void
}

/** What every part of the scene reads in the same frame; written first by `Clock`. */
interface World {
  /** Seconds; stands still under reduced motion. */
  time: number
  started: boolean
  turnsKey: string
  tourStart: number
  frame: TourFrame
  previous: string | null
  turnStart: number
  /** Seconds of one round of all turns. */
  cycle: number
  /** Per module, when its vehicle leaves each stop in the first round, in `time`. */
  departures: Record<string, number[]>
  station: number
  vehicle: number
  sensor: number
}

const TOUR_LENGTH = pathLength(tourPath)
const CAMERA_DISTANCE = 600
const MAX_STEP = 0.1

const newWorld = (): World => ({
  time: 0,
  started: false,
  turnsKey: '',
  tourStart: 0,
  frame: { module: null, along: 0, site: null, work: 0 },
  previous: null,
  turnStart: 0,
  cycle: 1,
  departures: {},
  station: 0,
  vehicle: 0,
  sensor: 0,
})

interface ClockProps {
  worldRef: RefObject<World>
  turns: readonly Turn[]
  station: boolean
  vehicle: boolean
  sensor: boolean
  reduced: boolean
}

// Mounted first, so every other part reads the state of the same frame.
function Clock({ worldRef, turns, station, vehicle, sensor, reduced }: ClockProps) {
  const invalidate = useThree((state) => state.invalidate)
  useEffect(() => {
    invalidate()
  })

  useFrame((_, delta) => {
    const w = worldRef.current
    const step = Math.min(delta, MAX_STEP)
    const settled = reduced || !w.started
    w.started = true
    if (!reduced) w.time += step

    const turnsKey = turns.map(({ module }) => module).join()
    if (turnsKey !== w.turnsKey) {
      w.turnsKey = turnsKey
      w.tourStart = w.time
      w.departures = Object.fromEntries(
        turns.map(({ module }) => [
          module,
          firstDepartures(turns, TOUR_LENGTH, module).map((seconds) => w.tourStart + seconds),
        ]),
      )
    }
    w.cycle = Math.max(1, cycleSeconds(turns, TOUR_LENGTH))
    const frame = tourFrame(turns, TOUR_LENGTH, w.time - w.tourStart)
    if (frame.module !== w.frame.module || frame.along < w.frame.along - 0.5) {
      w.previous = w.frame.module
      w.turnStart = w.time
    }
    w.frame = frame

    const toward = (current: number, done: boolean, rate: number) =>
      settled ? Number(done) : damp(current, Number(done), rate, step)
    w.station = toward(w.station, station, 1.8)
    w.vehicle = toward(w.vehicle, vehicle, 3)
    w.sensor = toward(w.sensor, sensor, 1.8)
  })

  return null
}

const look = new Vector3()

interface RigProps {
  worldRef: RefObject<World>
  modules: readonly TownSceneModule[]
  places: Partial<Record<SetupStepKey, TownPlace>>
  hovered: SetupStepKey | null
  focus: SetupStepKey | null
  reduced: boolean
  pointerInside: RefObject<boolean>
}

function Rig({ worldRef, modules, places, hovered, focus, reduced, pointerInside }: RigProps) {
  const invalidate = useThree((state) => state.invalidate)
  const current = useRef<Shot | null>(null)
  useEffect(() => {
    invalidate()
  })

  useFrame(({ camera, size }, delta) => {
    const { frame } = worldRef.current
    const workingSite =
      frame.site === null
        ? undefined
        : modules.find(({ key }) => key === frame.module)?.sites[frame.site]
    const { shot, cut } = cameraGoal(
      {
        celebrating: (focus && places[focus]?.shot) ?? null,
        hovered: (hovered && places[hovered]?.shot) ?? null,
        working: workingSite ? shotFor([workingSite], WORK_ZOOM) : null,
        pointerInside: pointerInside.current,
        reduced,
      },
      shots.town,
    )

    const from = current.current
    const step = Math.min(delta, MAX_STEP)
    const next: Shot =
      cut || !from
        ? shot
        : {
            at: [
              damp(from.at[0], shot.at[0], 2.6, step),
              damp(from.at[1], shot.at[1], 2.6, step),
              damp(from.at[2], shot.at[2], 2.6, step),
            ],
            // Zoom is a ratio, so it moves evenly on a log scale.
            zoom: Math.exp(damp(Math.log(from.zoom), Math.log(shot.zoom), 2.6, step)),
          }
    current.current = next

    const fit = overviewZoom(size.width, size.height, townBox)
    look.set(next.at[0], next.at[1], next.at[2])
    camera.position.set(
      look.x + CAMERA_DISTANCE,
      look.y + CAMERA_DISTANCE,
      look.z + CAMERA_DISTANCE,
    )
    camera.lookAt(look)
    camera.zoom = fit * next.zoom
    camera.updateProjectionMatrix()
    // The markers project through this camera later in the same frame.
    camera.updateMatrixWorld()
  })

  return null
}

function Town() {
  return (
    <>
      <mesh geometry={groundGeometry}>
        <meshLambertMaterial color={townColors.ground} />
      </mesh>
      <mesh geometry={shadowGeometry}>
        <meshBasicMaterial color={townColors.shadow} transparent opacity={0.1} depthWrite={false} />
      </mesh>
      <mesh geometry={townGeometry}>
        <meshLambertMaterial vertexColors flatShading />
      </mesh>
    </>
  )
}

/** Open: corner marks on the plot. Done: the hall rises. */
function Depot({ worldRef }: { worldRef: RefObject<World> }) {
  const hall = useRef<Group>(null)
  const marks = useRef<Mesh>(null)

  useFrame(() => {
    const { station } = worldRef.current
    if (hall.current) {
      hall.current.visible = station > 0.01
      hall.current.scale.set(1, Math.max(0.001, easeOut(station)), 1)
    }
    if (marks.current) marks.current.visible = station < 0.5
  })

  return (
    <>
      <group ref={hall} visible={false}>
        <mesh geometry={hallGeometry}>
          <meshLambertMaterial vertexColors flatShading />
        </mesh>
      </group>
      <mesh ref={marks} geometry={plotMarksGeometry}>
        <meshBasicMaterial vertexColors />
      </mesh>
    </>
  )
}

const MAST = 2.6
const gatewayTop = [gatewayAt[0], gatewayAt[1] + MAST + 0.5, gatewayAt[2]] as const

/** A gateway on the roof, sending rings once a sensor is connected. */
function Gateway({ worldRef, isStatic }: { worldRef: RefObject<World>; isStatic: boolean }) {
  const body = useRef<Group>(null)

  useFrame(() => {
    const { sensor } = worldRef.current
    if (!body.current) return
    body.current.visible = sensor > 0.01
    body.current.scale.setScalar(Math.max(0.001, easeOut(sensor)))
  })

  return (
    <>
      <group ref={body} position={[gatewayAt[0], gatewayAt[1], gatewayAt[2]]} visible={false}>
        <mesh position={[0, MAST / 2, 0]}>
          <cylinderGeometry args={[0.12, 0.16, MAST, 8]} />
          <meshLambertMaterial color={townColors.vehicleBody} />
        </mesh>
        <mesh position={[0, MAST * 0.6, 0.3]}>
          <boxGeometry args={[1.1, 0.8, 0.6]} />
          <meshLambertMaterial color={townColors.blockTop} />
        </mesh>
        <mesh position={[0, MAST + 0.12, 0]}>
          <cylinderGeometry args={[0.22, 0.22, 0.24, 10]} />
          <meshBasicMaterial color={townColors.refill} />
        </mesh>
      </group>
      <SignalRings
        at={gatewayTop}
        isStatic={isStatic}
        strength={() => (worldRef.current.sensor > 0.9 ? worldRef.current.sensor : 0)}
      />
    </>
  )
}

interface ModuleClockProps {
  worldRef: RefObject<World>
  module: TownSceneModule
  stateRef: RefObject<TownModuleState>
  /** The module has a turn on the tour. */
  driving: boolean
  reduced: boolean
}

// A sibling before the module's parts, so they read this frame's state.
function ModuleClock({ worldRef, module, stateRef, driving, reduced }: ModuleClockProps) {
  const served = useRef<(number | null)[]>([])
  const started = useRef(false)

  useFrame((_, delta) => {
    const w = worldRef.current
    const s = stateRef.current
    const settled = reduced || !started.current
    started.current = true
    const mine = w.frame.module === module.key

    s.time = w.time
    s.grown = settled
      ? Number(module.done)
      : damp(s.grown, Number(module.done), 1.5, Math.min(delta, MAX_STEP))
    s.sensor = w.sensor
    s.site = mine ? w.frame.site : null
    s.along = null
    s.work = s.site === null ? 0 : w.frame.work
    if (s.site !== null) served.current[s.site] = w.time
    s.due = reduced
      ? module.sites.map(() => (driving ? 0 : 1))
      : siteDue(
          served.current,
          w.departures[module.key] ?? [],
          module.sites.length,
          w.time,
          w.cycle,
        )
  })

  return null
}

const markRing = 1.3

/** The core's mark on each empty site while the module's step is open. */
function SiteMarks({
  sites,
  state,
}: {
  sites: readonly TownSite[]
  state: RefObject<TownModuleState>
}) {
  const materials = useRef<(MeshBasicMaterial | null)[]>([])
  const group = useRef<Group>(null)

  useFrame(() => {
    const strength = 1 - state.current.grown
    for (const material of materials.current) if (material) material.opacity = 0.7 * strength
    if (group.current) group.current.visible = strength > 0.01
  })

  return (
    <group ref={group}>
      {sites.map(({ at: [x, z] }, index) => (
        <mesh key={`${x},${z}`} position={[x, 0.06, z]} rotation={[-Math.PI / 2, 0, 0]}>
          <ringGeometry args={[markRing - 0.22, markRing, 32]} />
          <meshBasicMaterial
            ref={(material) => {
              materials.current[index] = material
            }}
            color={townColors.stop}
            transparent
            depthWrite={false}
            side={DoubleSide}
          />
        </mesh>
      ))}
    </group>
  )
}

interface TruckProps {
  worldRef: RefObject<World>
  module: TownSceneModule
  Body: ComponentType<TownTruckProps>
  bay: (typeof parkingBays)[number]
  state: RefObject<TownModuleState>
  reduced: boolean
}

function Truck({ worldRef, module, Body, bay, state, reduced }: TruckProps) {
  const body = useRef<Group>(null)
  const wheels = useRef<Group[]>([])

  useFrame(() => {
    const w = worldRef.current
    const group = body.current
    if (!group) return
    group.visible = w.vehicle > 0.01
    group.scale.setScalar(Math.max(0.001, easeOut(w.vehicle)))
    const pose = truckPose(module.key, bay, {
      frame: w.frame,
      previous: w.previous,
      sinceTurn: w.time - w.turnStart,
    })
    group.position.set(pose.at[0], roadHeight, pose.at[1])
    group.rotation.y = pose.heading
    if (w.frame.module === module.key && w.frame.along > 0) {
      const spin = (w.frame.along * TOUR_LENGTH) / WHEEL_RADIUS
      for (const wheel of wheels.current) wheel.rotation.x = spin
    }
  })

  return (
    <group ref={body} visible={false}>
      <Body
        sites={module.sites}
        plot={module.plot}
        line={module.line}
        state={state}
        wheels={wheels}
        isStatic={reduced}
      />
    </group>
  )
}

interface ModuleActorsProps {
  worldRef: RefObject<World>
  module: TownSceneModule
  index: number
  driving: boolean
  reduced: boolean
}

function ModuleActors({ worldRef, module, index, driving, reduced }: ModuleActorsProps) {
  const state = useRef<TownModuleState>({
    grown: 0,
    sensor: 0,
    site: null,
    along: null,
    work: 0,
    due: module.sites.map(() => 1),
    time: 0,
  })
  const { Objects, Truck: Body, Work } = module.parts
  const bay = parkingBays[index % parkingBays.length]
  const ground = { sites: module.sites, plot: module.plot, line: module.line }

  return (
    <>
      <ModuleClock
        worldRef={worldRef}
        module={module}
        stateRef={state}
        driving={driving}
        reduced={reduced}
      />
      <SiteMarks sites={module.sites} state={state} />
      {/* A module's own parts failing must not take the town down with them. */}
      <SectionBoundary fallback={null}>
        <Objects {...ground} state={state} isStatic={reduced} />
        {Work && <Work {...ground} state={state} isStatic={reduced} />}
        {Body && (
          <Truck
            worldRef={worldRef}
            module={module}
            Body={Body}
            bay={bay}
            state={state}
            reduced={reduced}
          />
        )}
      </SectionBoundary>
    </>
  )
}

const projected = new Vector3()

interface MarkersProps {
  places: Partial<Record<SetupStepKey, TownPlace>>
  /** The step whose card shows: a message's step, else the hovered one. */
  carded: SetupStepKey | null
  markersRef: RefObject<Map<SetupStepKey, HTMLElement>>
  cardRef: RefObject<HTMLElement | null>
}

interface CardSize {
  width: number
  height: number
}

/** The card's size, read when it changes rather than in every frame, which would force a layout per frame. */
function useCardSize(cardRef: RefObject<HTMLElement | null>, carded: SetupStepKey | null) {
  const invalidate = useThree((state) => state.invalidate)
  const sizeRef = useRef<CardSize | null>(null)

  useEffect(() => {
    const card = cardRef.current
    if (!card) return
    // An empty card measures 0; the placement then assumes a card of the usual size.
    const measure = () => {
      const { offsetWidth: width, offsetHeight: height } = card
      sizeRef.current = width > 0 && height > 0 ? { width, height } : null
      invalidate()
    }
    measure()
    if (typeof ResizeObserver === 'undefined') return
    const observer = new ResizeObserver(measure)
    observer.observe(card)
    return () => observer.disconnect()
  }, [cardRef, carded, invalidate])

  return sizeRef
}

// The markers and the card are html over the canvas; this keeps them on their places.
function Markers({ places, carded, markersRef, cardRef }: MarkersProps) {
  const cardSizeRef = useCardSize(cardRef, carded)

  useFrame(({ camera, size }) => {
    const screen = (place: TownPlace): readonly [number, number] => {
      projected.set(place.anchor[0], place.anchor[1], place.anchor[2]).project(camera)
      return [((projected.x + 1) / 2) * size.width, ((1 - projected.y) / 2) * size.height]
    }

    markersRef.current.forEach((node, key) => {
      const place = places[key]
      if (!place) return
      const [left, top] = screen(place)
      placeMarker(node, left, top)
    })

    const active = carded && places[carded]
    if (!active || !cardRef.current) return
    const measured = cardSizeRef.current
    const placement = placeCard(
      screen(active),
      size,
      measured?.width ?? CARD_WIDTH,
      measured?.height,
    )
    const style = cardRef.current.style
    style.left = `${placement.left}px`
    style.top = 'top' in placement ? `${placement.top}px` : ''
    style.bottom = 'bottom' in placement ? `${placement.bottom}px` : ''
  })

  return null
}

function FirstFrame({ onFrame }: { onFrame: () => void }) {
  const reported = useRef(false)
  useFrame(() => {
    if (reported.current) return
    reported.current = true
    onFrame()
  })
  return null
}

function ContextWatch({ onLost }: { onLost: () => void }) {
  const gl = useThree((state) => state.gl)

  useEffect(() => {
    const canvas = gl.domElement
    canvas.addEventListener('webglcontextlost', onLost)
    return () => canvas.removeEventListener('webglcontextlost', onLost)
  }, [gl, onLost])

  return null
}

/**
 * The town as the landing page draws it: one merged geometry for everything
 * that stands still, and the pieces of each step and module on top of it.
 * Fiber releases the WebGL context when the canvas unmounts.
 */
function TownScene({
  modules,
  station,
  vehicle,
  sensor,
  places,
  hovered,
  focus,
  reduced,
  running,
  pointerInside,
  markersRef,
  cardRef,
  onReady,
  onContextLost,
}: TownSceneProps) {
  const worldRef = useRef<World>(newWorld())
  const turns = turnsOf(modules, vehicle)

  // Same light as the landing page: ambient and key together come to a little
  // over pi on the lit faces, so the pale walls stay pale without clipping.
  return (
    <div aria-hidden className="absolute inset-0">
      <Canvas
        flat
        orthographic
        dpr={[1, 1.5]}
        frameloop={running ? 'always' : 'demand'}
        camera={{
          position: [CAMERA_DISTANCE, CAMERA_DISTANCE, CAMERA_DISTANCE],
          near: 1,
          far: 3000,
          zoom: 1,
        }}
        gl={{ antialias: true, alpha: true }}
      >
        <ContextWatch onLost={onContextLost} />
        <Clock
          worldRef={worldRef}
          turns={turns}
          station={station}
          vehicle={vehicle}
          sensor={sensor}
          reduced={reduced}
        />
        <Rig
          worldRef={worldRef}
          modules={modules}
          places={places}
          hovered={hovered}
          focus={focus}
          reduced={reduced}
          pointerInside={pointerInside}
        />
        <ambientLight intensity={2.2} />
        <directionalLight position={[-30, 60, 80]} intensity={1.35} />
        <Town />
        <Depot worldRef={worldRef} />
        <Gateway worldRef={worldRef} isStatic={reduced} />
        {modules.map((module, index) => (
          <ModuleActors
            key={module.key}
            worldRef={worldRef}
            module={module}
            index={index}
            driving={turns.some((turn) => turn.module === module.key)}
            reduced={reduced}
          />
        ))}
        <Markers
          places={places}
          carded={focus ?? hovered}
          markersRef={markersRef}
          cardRef={cardRef}
        />
        {onReady && <FirstFrame onFrame={onReady} />}
      </Canvas>
    </div>
  )
}

export default TownScene
