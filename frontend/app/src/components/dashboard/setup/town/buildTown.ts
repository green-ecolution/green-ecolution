import {
  AmbientLight,
  type BufferGeometry,
  CylinderGeometry,
  DirectionalLight,
  ExtrudeGeometry,
  Group,
  type Material,
  Mesh,
  MeshBasicMaterial,
  NoToneMapping,
  type Object3D,
  OrthographicCamera,
  Raycaster,
  RingGeometry,
  Scene,
  Vector2,
  Vector3,
  WebGLRenderer,
} from 'three'
import type { SetupStepKey } from '../setupSteps'
import { facadeTones, townColors as C } from './palette'
import { rounded, townKit } from './townKit'
import { townAreaKeys, townAreas } from './townAreas'

export type ScreenPoint = readonly [x: number, y: number]

export interface TownFrame {
  done: Readonly<Record<SetupStepKey, boolean>>
  hovered: SetupStepKey | null
  /** Reduced motion: jump to the final state and hold every loop still. */
  still: boolean
}

export interface Town {
  /** Sizes the drawing buffer and returns the marker positions in CSS pixels, or null while unsized. */
  resize(width: number, height: number): Record<SetupStepKey, ScreenPoint> | null
  advance(dt: number, time: number, frame: TownFrame): void
  render(): void
  /** The area under a point given in normalized device coordinates. */
  pick(x: number, y: number): SetupStepKey | null
  dispose(): void
  /** Hands the WebGL context back to the browser; the canvas cannot draw again afterwards. */
  loseContext(): void
}

export const ease = (t: number) => 1 - Math.pow(1 - Math.min(1, Math.max(0, t)), 3)

const DRIVE_PATH = [
  [-5.3, 13.5],
  [-5.3, 1],
  [8.2, 1],
] as const
const DRIVE_SEGMENTS = DRIVE_PATH.slice(1).map(([x, z], i) =>
  Math.hypot(x - DRIVE_PATH[i][0], z - DRIVE_PATH[i][1]),
)
const DRIVE_LENGTH = DRIVE_SEGMENTS.reduce((sum, length) => sum + length, 0)
const DRIVE_SPEED = 4.5
const DRIVE_WAIT = 2.2
export const DRIVE_CYCLE = (2 * DRIVE_LENGTH) / DRIVE_SPEED + 2 * DRIVE_WAIT

/** Waits in the bay, drives via the road to the street trees, waits there and backs the same way. */
export function truckPose(elapsed: number): { x: number; z: number; heading: number } {
  const t = ((elapsed % DRIVE_CYCLE) + DRIVE_CYCLE) % DRIVE_CYCLE
  const travel = DRIVE_LENGTH / DRIVE_SPEED
  let u: number
  let back = false
  if (t < DRIVE_WAIT) u = 0
  else if (t < DRIVE_WAIT + travel) u = (t - DRIVE_WAIT) * DRIVE_SPEED
  else if (t < 2 * DRIVE_WAIT + travel) u = DRIVE_LENGTH
  else {
    u = DRIVE_LENGTH - (t - 2 * DRIVE_WAIT - travel) * DRIVE_SPEED
    back = true
  }
  let i = 0
  while (i < DRIVE_SEGMENTS.length - 1 && u > DRIVE_SEGMENTS[i]) {
    u -= DRIVE_SEGMENTS[i]
    i++
  }
  const [ax, az] = DRIVE_PATH[i]
  const [bx, bz] = DRIVE_PATH[i + 1]
  const f = Math.min(1, u / DRIVE_SEGMENTS[i])
  let dx = bx - ax
  let dz = bz - az
  if (back) {
    dx = -dx
    dz = -dz
  }
  if (t < DRIVE_WAIT) {
    dx = 0
    dz = -1
  }
  return { x: ax + (bx - ax) * f, z: az + (bz - az) * f, heading: Math.atan2(-dz, dx) }
}

const CAMERA_DISTANCE = 80
const SCENE_BOUNDS = { x: [-23, 23], y: [-1.2, 9], z: [-18, 18] } as const

export function createTown(canvas: HTMLCanvasElement, pixelRatio: number): Town {
  const renderer = new WebGLRenderer({ canvas, antialias: true, alpha: true })
  renderer.toneMapping = NoToneMapping
  renderer.setPixelRatio(Math.min(pixelRatio, 2))
  const scene = new Scene()
  scene.add(new AmbientLight('#ffffff', 2.2))
  const sun = new DirectionalLight('#ffffff', 1.35)
  sun.position.set(-30, 60, 80)
  scene.add(sun)
  const camera = new OrthographicCamera(-1, 1, 1, -1, 1, 400)
  camera.position.set(CAMERA_DISTANCE, CAMERA_DISTANCE, CAMERA_DISTANCE)
  camera.lookAt(0, 0, 0)

  const { mat, unitBox, box, cyl, slab, house, tree, pit } = townKit()
  const city = new Group()
  scene.add(city)
  slab(city, 0, 0, 46, 36, 3, 1.2, C.groundSide, -1.2)
  slab(city, 0, 0, 46, 36, 3, 0.02, C.ground, -0.02)
  box(city, 0, 0, 1, 46, 0.1, 3.2, C.road)
  box(city, -2, 0, 0, 3.2, 0.1, 36, C.road)
  for (let x = -20; x <= 20; x += 3)
    if (Math.abs(x + 2) > 2.5) box(city, x, 0.1, 1, 1.4, 0.02, 0.18, C.roadLine)
  for (let z = -16; z <= 16; z += 3)
    if (Math.abs(z - 1) > 2.5) box(city, -2, 0.1, z, 0.18, 0.02, 1.4, C.roadLine)

  house(city, -6.5, -13.5, 4, 4, 3.4, facadeTones[1], true)
  house(city, -6.5, -5.5, 4, 3.6, 2.8, facadeTones[3], false)
  house(city, 5, 12, 6, 5, 4.2, facadeTones[0], false)
  house(city, 14, 12, 7, 5, 5.2, facadeTones[2], false)
  house(city, -18, 14, 5, 4, 3, facadeTones[3], true)
  for (const [x, z, s] of [
    [-20, -3, 0.8],
    [19.5, -15, 0.9],
    [20, 6, 0.8],
    [-20, 3.5, 0.7],
    [1.5, -15.5, 0.75],
  ] as const)
    tree(city, x, z, s)

  // Town hall: the flag goes up once a task area is on.
  const hall = new Group()
  city.add(hall)
  house(hall, -12, -9, 9, 6, 5, facadeTones[2], true)
  box(hall, -17.2, 0, -9, 2.6, 8.5, 2.6, facadeTones[0])
  box(hall, -17.2, 8.5, -9, 3, 0.3, 3, C.roof)
  cyl(hall, -17.2, 8.8, -9, 0.08, 4, C.body)
  const flag = box(hall, -16.4, 0, -9, 1.6, 1, 0.08, C.road)

  // Park: trees grow out of their pits, one after another.
  slab(city, 11, -8.5, 18, 11, 1.6, 0.15, C.lawn)
  const parkSpots = [
    [5, -11.5],
    [9, -12],
    [13.5, -11],
    [17, -12.2],
    [7, -6],
    [12, -5.5],
    [16.5, -6.5],
  ] as const
  for (const [x, z] of parkSpots) pit(city, x, z)
  const parkTrees = parkSpots.map(([x, z], i) => tree(city, x, z, i % 2 ? 0.85 : 1))

  // Depot pad: hall and standpipe rise once the station exists.
  slab(city, -14, 7, 11, 6.5, 0.8, 0.12, C.kerb)
  const marks = new Group()
  city.add(marks)
  for (const [x, z] of [
    [-19, 4.3],
    [-9, 4.3],
    [-19, 9.7],
    [-9, 9.7],
  ] as const)
    box(marks, x, 0.12, z, 0.9, 0.08, 0.9, C.gable)
  const depot = new Group()
  depot.position.set(-15, 0, 7)
  city.add(depot)
  box(depot, 0, 0.12, 0, 7, 3.4, 4.6, C.depot)
  box(depot, 0, 3.52, 0, 7.4, 0.3, 5, C.depotRoof)
  box(depot, 1.2, 0.12, 2.32, 2.6, 2.4, 0.08, C.door)
  const pipe = new Group()
  pipe.position.set(-9.8, 0, 7)
  city.add(pipe)
  cyl(pipe, 0, 0.12, 0, 0.7, 0.3, C.kerb)
  cyl(pipe, 0, 0.4, 0, 0.25, 2.2, C.standpipe)
  box(pipe, 0, 2.3, 0, 1.6, 0.3, 0.3, C.standpipe)

  // Driveway and bay of the truck.
  box(city, -5.3, 0, 5.8, 3, 0.06, 6.4, C.kerb)
  slab(city, -5.3, 12.8, 3.6, 7.6, 0.4, 0.08, C.kerb)
  for (const z of [9.4, 16.2]) box(city, -5.3, 0.08, z, 3.2, 0.03, 0.15, C.gable)
  const truck = new Group()
  city.add(truck)
  const wheelGeo = new CylinderGeometry(0.5, 0.5, 0.4, 14)
  wheelGeo.rotateX(Math.PI / 2)
  box(truck, 1.6, 0.5, 0, 1.6, 1.6, 2, C.body)
  box(truck, 2.42, 1.2, 0, 0.05, 0.7, 1.6, C.glass)
  const tankGeo = new CylinderGeometry(0.95, 0.95, 3, 18)
  tankGeo.rotateZ(Math.PI / 2)
  const tank = new Mesh(tankGeo, mat(C.tank))
  tank.position.set(-0.8, 1.55, 0)
  truck.add(tank)
  box(truck, -0.6, 0.45, 0, 4.6, 0.3, 1.9, C.body)
  for (const [x, z] of [
    [1.6, 1],
    [1.6, -1],
    [-1.6, 1],
    [-1.6, -1],
  ] as const) {
    const wheel = new Mesh(wheelGeo, mat(C.wheel))
    wheel.position.set(x, 0.5, z)
    truck.add(wheel)
  }

  // Street trees: a probe sends rings up to the gateway on the roof.
  for (const x of [4, 9, 14]) {
    pit(city, x, 4.6)
    tree(city, x, 4.6, 0.9)
  }
  const probe = new Group()
  probe.position.set(10.1, 0, 5.4)
  city.add(probe)
  box(probe, 0, 0, 0, 0.35, 1.2, 0.35, C.body)
  box(probe, 0, 1.2, 0, 0.5, 0.2, 0.5, C.refill)
  const gate = new Group()
  gate.position.set(15.5, 5.2, 11)
  city.add(gate)
  cyl(gate, 0, 0.1, 0, 0.12, 3.6, C.body)
  box(gate, 0, 2.2, 0, 1.1, 0.8, 0.6, C.tank)
  cyl(gate, 0, 3.7, 0, 0.2, 0.25, C.refill)
  const ringGeo = new RingGeometry(0.9, 1.05, 40)
  ringGeo.rotateX(-Math.PI / 2)
  const rings = [0, 1, 2].map(() => {
    const m = new Mesh(
      ringGeo,
      new MeshBasicMaterial({ color: C.refill, transparent: true, opacity: 0, depthWrite: false }),
    )
    m.position.set(10.1, 1.5, 5.4)
    city.add(m)
    return m
  })

  const frames = new Map<SetupStepKey, Mesh<ExtrudeGeometry, MeshBasicMaterial>>()
  const hits: Mesh[] = []
  const hitMat = new MeshBasicMaterial({ visible: false })
  for (const key of townAreaKeys) {
    const [x, z, w, d] = townAreas[key].rect
    const outline = rounded(w, d, 1.2)
    outline.holes.push(rounded(w - 0.7, d - 0.7, 0.9))
    const geo = new ExtrudeGeometry(outline, { depth: 0.06, bevelEnabled: false })
    geo.rotateX(-Math.PI / 2)
    const frame = new Mesh(
      geo,
      new MeshBasicMaterial({ color: C.refill, transparent: true, opacity: 0, depthWrite: false }),
    )
    frame.position.set(x, 0.2, z)
    frame.visible = false
    city.add(frame)
    frames.set(key, frame)
    const hit = new Mesh(unitBox, hitMat)
    hit.position.set(x, 3, z)
    hit.scale.set(w, 6, d)
    hit.userData.step = key
    city.add(hit)
    hits.push(hit)
  }

  let progress: Record<SetupStepKey, number> | null = null
  let driveTime = 0
  const raycaster = new Raycaster()
  const pointer = new Vector2()

  const grow = (object: Object3D, amount: number) => {
    object.scale.setScalar(Math.max(0.001, amount))
    object.visible = amount > 0.01
  }

  return {
    resize(width, height) {
      if (!width || !height) return null
      renderer.setSize(width, height, false)
      camera.updateMatrixWorld()
      let [x0, x1, y0, y1] = [Infinity, -Infinity, Infinity, -Infinity]
      for (const x of SCENE_BOUNDS.x)
        for (const z of SCENE_BOUNDS.z)
          for (const y of SCENE_BOUNDS.y) {
            const v = new Vector3(x, y, z).applyMatrix4(camera.matrixWorldInverse)
            x0 = Math.min(x0, v.x)
            x1 = Math.max(x1, v.x)
            y0 = Math.min(y0, v.y)
            y1 = Math.max(y1, v.y)
          }
      const aspect = width / height
      const h = Math.max(y1 - y0, (x1 - x0) / aspect) * 1.06
      const w = h * aspect
      const cx = (x0 + x1) / 2
      const cy = (y0 + y1) / 2 + h * 0.02
      camera.left = cx - w / 2
      camera.right = cx + w / 2
      camera.top = cy + h / 2
      camera.bottom = cy - h / 2
      camera.updateProjectionMatrix()
      const points = {} as Record<SetupStepKey, ScreenPoint>
      for (const key of townAreaKeys) {
        const v = new Vector3(...townAreas[key].anchor).project(camera)
        points[key] = [((v.x + 1) / 2) * width, ((1 - v.y) / 2) * height]
      }
      return points
    },

    advance(dt, time, { done, hovered, still }) {
      const target = (key: SetupStepKey) => (done[key] ? 1 : 0)
      const k = still ? 1 : 1 - Math.exp(-dt * 2.2)
      const next = {} as Record<SetupStepKey, number>
      for (const key of townAreaKeys) {
        const from = progress?.[key] ?? target(key)
        next[key] = from + (target(key) - from) * k
      }
      progress = next
      const { modules, objects, station, vehicle, sensor } = next

      flag.position.y = 6 + ease(modules) * 6.2
      flag.visible = modules > 0.02
      parkTrees.forEach((t, i) => grow(t, ease(objects * 1.5 - i * 0.08)))
      marks.visible = station < 0.5
      depot.scale.set(1, Math.max(0.001, ease(station)), 1)
      depot.visible = station > 0.01
      pipe.scale.setScalar(Math.max(0.001, ease(station * 1.3 - 0.3)))
      pipe.visible = station > 0.25
      grow(probe, ease(sensor))
      grow(gate, ease(sensor))
      rings.forEach((ring, i) => {
        const phase = still ? 0.4 : (time * 0.6 + i / 3) % 1
        ring.scale.setScalar(1 + phase * 3.2)
        ring.material.opacity = sensor > 0.9 ? (1 - phase) * 0.8 : 0
      })

      truck.visible = vehicle > 0.01
      truck.scale.setScalar(Math.max(0.001, ease(vehicle)))
      if (vehicle > 0.95 && !still) driveTime = (driveTime + dt) % DRIVE_CYCLE
      const pose = truckPose(driveTime)
      truck.position.set(pose.x, 0.06, pose.z)
      truck.rotation.y = pose.heading

      for (const [key, frame] of frames) {
        const goal = hovered === key ? 0.9 : 0
        const material = frame.material
        material.opacity = still
          ? goal
          : material.opacity + (goal - material.opacity) * Math.min(1, dt * 12)
        frame.visible = material.opacity > 0.01
      }
    },

    render() {
      renderer.render(scene, camera)
    },

    pick(x, y) {
      pointer.set(x, y)
      raycaster.setFromCamera(pointer, camera)
      const hit = raycaster.intersectObjects(hits, false)[0]
      return (hit?.object.userData.step as SetupStepKey | undefined) ?? null
    },

    dispose() {
      const geometries = new Set<BufferGeometry>()
      const materials = new Set<Material>()
      scene.traverse((object) => {
        if (object instanceof Mesh) {
          geometries.add(object.geometry as BufferGeometry)
          const material = object.material as Material | Material[]
          for (const m of Array.isArray(material) ? material : [material]) materials.add(m)
        }
      })
      geometries.forEach((geometry) => geometry.dispose())
      materials.forEach((material) => material.dispose())
      renderer.dispose()
    },

    loseContext() {
      renderer.forceContextLoss()
    },
  }
}
