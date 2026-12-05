import { Canvas, useFrame, useThree } from '@react-three/fiber'
import { useEffect, useRef, type ComponentType, type RefObject } from 'react'
import { DoubleSide, Vector3, type Group, type Mesh, type MeshBasicMaterial } from 'three'
import { damp } from '@green-ecolution/module-kit/components/town/damp'
import { easeOut } from '@green-ecolution/module-kit/components/town/growth'
import { townColors } from '@green-ecolution/module-kit/components/town/palette'
import { pathLength } from '@green-ecolution/module-kit/components/town/path'
import { SignalRings } from '@green-ecolution/module-kit/components/town/SignalRings'
import type {
  TownModuleParts,
  TownModuleState,
  TownTruckProps,
} from '@green-ecolution/module-kit/components/town/types'
import { WHEEL_RADIUS } from '@green-ecolution/module-kit/components/town/VehicleBase'
import { SectionBoundary } from '@/components/dashboard/SectionBoundary'
import type { SetupStepKey } from '../setupSteps'
import { cameraGoal, overviewZoom, WORK_ZOOM, type Shot } from './camera'
import {
  firstDepartures,
  restingFrame,
  siteDue,
  tourSchedule,
  writeFrame,
  type Schedule,
  type Turn,
  type VehicleFrame,
} from './choreography'
import { townDressing, type TownDressing } from './dressing'
import { placeMarker, spreadMarkers, type ScreenSpot } from './markerPlacement'
import { baysOf, truckPose, truckRolled, type Berth } from './parking'
import { CARD_WIDTH, placeCard } from './placeCard'
import { groundShot, shotFor, turnsOf, type TourModule } from './sites'
import {
  dressedGeometry,
  groundGeometry,
  hallGeometry,
  padMarksGeometry,
  plotMarksGeometry,
} from './townGeometry'
import type { TownPlace } from './townPlaces'
import { gatewayAt, roadHeight, shots, tourPath, townBox } from './townPlan'

export interface TownSceneModule extends TourModule {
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
  plan: Schedule | null
  tourStart: number
  /** Per module with a turn, where its vehicle is; written in place every frame. */
  frames: Record<string, VehicleFrame>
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
  plan: null,
  tourStart: 0,
  frames: {},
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

    // `turnsOf` builds new turns on every render; the schedule is solved again only when they differ.
    const turnsKey = turns
      .map(
        ({ module, stops, berth }) =>
          `${module}:${berth}:${stops.map((at) => at.toFixed(5)).join()}`,
      )
      .join('|')
    if (turnsKey !== w.turnsKey || !w.plan) {
      const plan = tourSchedule(turns, TOUR_LENGTH)
      w.turnsKey = turnsKey
      w.plan = plan
      w.tourStart = w.time
      w.frames = Object.fromEntries(turns.map(({ module }) => [module, restingFrame()]))
      w.departures = Object.fromEntries(
        turns.map(({ module }, index) => [
          module,
          firstDepartures(plan, index).map((seconds) => w.tourStart + seconds),
        ]),
      )
    }
    const { plan } = w
    w.cycle = plan.cycle
    plan.turns.forEach(({ module }, index) => {
      const frame = (w.frames[module] ??= restingFrame())
      if (reduced) Object.assign(frame, restingFrame())
      else writeFrame(plan, index, w.time - w.tourStart, frame)
    })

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

// The hold that began last: of the vehicles at work, the one with the least work done.
function workingShot(
  modules: readonly TownSceneModule[],
  frames: Record<string, VehicleFrame>,
): Shot | null {
  let latest: { module: TownSceneModule; site: number; work: number } | null = null
  for (const module of modules) {
    const frame = frames[module.key] as VehicleFrame | undefined
    if (frame?.site == null) continue
    if (!latest || frame.work < latest.work) latest = { module, site: frame.site, work: frame.work }
  }
  if (!latest) return null
  const { module, site } = latest
  if (module.plot) return groundShot([module.plot.stop.at, module.plot.at], WORK_ZOOM)
  const served = module.sites[site] as TownSceneModule['sites'][number] | undefined
  return served ? shotFor([served], WORK_ZOOM) : null
}

function Rig({ worldRef, modules, places, hovered, focus, reduced, pointerInside }: RigProps) {
  const invalidate = useThree((state) => state.invalidate)
  const current = useRef<Shot | null>(null)
  useEffect(() => {
    invalidate()
  })

  useFrame(({ camera, size }, delta) => {
    const { shot, cut } = cameraGoal(
      {
        celebrating: (focus && places[focus]?.shot) ?? null,
        hovered: (hovered && places[hovered]?.shot) ?? null,
        working: workingShot(modules, worldRef.current.frames),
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

function Town({ dressing }: { dressing: TownDressing }) {
  const { town, shadow } = dressedGeometry(dressing)
  return (
    <>
      <mesh geometry={groundGeometry}>
        <meshLambertMaterial color={townColors.ground} />
      </mesh>
      <mesh geometry={shadow}>
        <meshBasicMaterial color={townColors.shadow} transparent opacity={0.1} depthWrite={false} />
      </mesh>
      <mesh geometry={town}>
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
  const servedSites = useRef(module.sites)
  const started = useRef(false)

  useFrame((_, delta) => {
    const w = worldRef.current
    const s = stateRef.current
    const settled = reduced || !started.current
    started.current = true
    if (servedSites.current !== module.sites) {
      servedSites.current = module.sites
      served.current = []
    }
    const frame = w.frames[module.key] as VehicleFrame | undefined

    s.time = w.time
    s.grown = settled
      ? Number(module.done)
      : damp(s.grown, Number(module.done), 1.5, Math.min(delta, MAX_STEP))
    s.sensor = w.sensor
    s.site = frame?.site ?? null
    s.along = frame?.along ?? null
    s.work = frame?.work ?? 0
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

const siteRing = { inner: 1.08, outer: 1.3 } as const
const postRing = { inner: 0.38, outer: 0.58 } as const
const MARK_LIFT = 0.06

/** The core's marks on the module's empty ground while its step is open: a ring per site or post, corners on a plot. */
function GroundMarks({
  module,
  state,
}: {
  module: TownSceneModule
  state: RefObject<TownModuleState>
}) {
  const materials = useRef<(MeshBasicMaterial | null)[]>([])
  const group = useRef<Group>(null)

  useFrame(() => {
    const strength = 1 - state.current.grown
    for (const material of materials.current) if (material) material.opacity = 0.7 * strength
    if (group.current) group.current.visible = strength > 0.01
  })

  const rings = [
    ...module.sites.map(({ at }) => ({ at, ring: siteRing })),
    ...(module.line?.posts ?? []).map((at) => ({ at, ring: postRing })),
  ]
  const markMaterial = (index: number) => (
    <meshBasicMaterial
      ref={(material) => {
        materials.current[index] = material
      }}
      color={townColors.stop}
      transparent
      depthWrite={false}
      side={DoubleSide}
    />
  )
  return (
    <group ref={group}>
      {rings.map(({ at: [x, z], ring }, index) => (
        <mesh key={`${x},${z}`} position={[x, MARK_LIFT, z]} rotation={[-Math.PI / 2, 0, 0]}>
          <ringGeometry args={[ring.inner, ring.outer, 32]} />
          {markMaterial(index)}
        </mesh>
      ))}
      {module.plot && (
        <mesh geometry={padMarksGeometry(module.plot)}>{markMaterial(rings.length)}</mesh>
      )}
    </group>
  )
}

interface TruckProps {
  worldRef: RefObject<World>
  module: TownSceneModule
  Body: ComponentType<TownTruckProps>
  berth: Berth
  state: RefObject<TownModuleState>
  reduced: boolean
}

const resting = restingFrame()
/** More ground than a vehicle covers in one frame step. */
const MAX_ROLL = 2

function Truck({ worldRef, module, Body, berth, state, reduced }: TruckProps) {
  const body = useRef<Group>(null)
  const wheels = useRef<Group[]>([])
  const roll = useRef({ last: 0, spin: 0 })

  useFrame(() => {
    const w = worldRef.current
    const group = body.current
    if (!group) return
    const frame = w.frames[module.key] ?? resting
    const pose = truckPose(berth, frame)
    // A vehicle that lives in the hall is out of sight inside it.
    group.visible = w.vehicle > 0.01 && pose !== null
    if (!pose) return
    group.scale.setScalar(Math.max(0.001, easeOut(w.vehicle)))
    group.position.set(pose.at[0], roadHeight, pose.at[1])
    group.rotation.y = pose.heading
    // Tour and manoeuvres count their distance each from their own start; a jump between them is
    // no rolling, so the wheels add up only the steps.
    const rolled = truckRolled(berth, frame)
    const step = rolled - roll.current.last
    roll.current.last = rolled
    if (Math.abs(step) < MAX_ROLL) roll.current.spin += step / WHEEL_RADIUS
    for (const wheel of wheels.current) wheel.rotation.x = roll.current.spin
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
  /** Where the module's vehicle waits; none for a module without one. */
  berth: Berth | undefined
  driving: boolean
  reduced: boolean
}

function ModuleActors({ worldRef, module, berth, driving, reduced }: ModuleActorsProps) {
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
      <GroundMarks module={module} state={state} />
      {/* A module's own parts failing must not take the town down with them. */}
      <SectionBoundary fallback={null}>
        <Objects {...ground} state={state} isStatic={reduced} />
        {Work && <Work {...ground} state={state} isStatic={reduced} />}
        {Body && berth && (
          <Truck
            worldRef={worldRef}
            module={module}
            Body={Body}
            berth={berth}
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
  // In step order, so of two markers on one spot the later one moves aside.
  const order = (Object.keys(places) as SetupStepKey[]).filter((key) => places[key])
  const spots = useRef<ScreenSpot[]>([])
  const sides = useRef<number[]>([])

  useFrame(({ camera, size }) => {
    for (const [index, key] of order.entries()) {
      const anchor = places[key]?.anchor ?? shots.town.at
      const spot = (spots.current[index] ??= [0, 0])
      projected.set(anchor[0], anchor[1], anchor[2]).project(camera)
      spot[0] = ((projected.x + 1) / 2) * size.width
      spot[1] = ((1 - projected.y) / 2) * size.height
    }
    spreadMarkers(spots.current, order.length, size.width, sides.current)

    let cardSpot: ScreenSpot | undefined
    for (const [index, key] of order.entries()) {
      const spot = spots.current[index]
      if (!spot) continue
      if (key === carded) cardSpot = spot
      const node = markersRef.current.get(key)
      if (node) placeMarker(node, spot[0], spot[1])
    }

    if (!cardSpot || !cardRef.current) return
    const measured = cardSizeRef.current
    const placement = placeCard(cardSpot, size, measured?.width ?? CARD_WIDTH, measured?.height)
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
  const bays = baysOf(modules)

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
        <Town dressing={townDressing(modules)} />
        <Depot worldRef={worldRef} />
        <Gateway worldRef={worldRef} isStatic={reduced} />
        {modules.map((module) => (
          <ModuleActors
            key={module.key}
            worldRef={worldRef}
            module={module}
            berth={bays[module.key]}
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
