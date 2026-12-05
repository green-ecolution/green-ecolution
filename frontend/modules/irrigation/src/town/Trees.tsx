import { useFrame } from '@react-three/fiber'
import { useRef, type RefObject } from 'react'
import type { Group, MeshLambertMaterial } from 'three'
import { unitCylinder, unitLobe } from '@green-ecolution/module-kit/components/town/geometry'
import { easeOut, siteGrowth } from '@green-ecolution/module-kit/components/town/growth'
import { townColors } from '@green-ecolution/module-kit/components/town/palette'
import { Pin } from '@green-ecolution/module-kit/components/town/Pin'
import { SignalRings } from '@green-ecolution/module-kit/components/town/SignalRings'
import type {
  TownModuleState,
  TownPartProps,
  TownSite,
} from '@green-ecolution/module-kit/components/town/types'
import { crownColor, crownDryness, sensorTone } from './crown'
import {
  canopyCentreHeight,
  lobes,
  PIT_TOP,
  pinHeight,
  pitColors,
  probeOffset,
  streetTree,
  treePit,
} from './trees'
import { wateringOf } from './waterJet'

// The pit is laid first, then the tree comes up out of it.
const PIT_SHARE = 0.35

interface SiteProps {
  site: TownSite
  index: number
  count: number
  state: RefObject<TownModuleState>
  isStatic: boolean
}

function StreetTreeAt({ site, index, count, state, isStatic }: SiteProps) {
  const pit = useRef<Group>(null)
  const tree = useRef<Group>(null)
  const crown = useRef<Group>(null)
  const lobeMaterials = useRef<(MeshLambertMaterial | null)[]>([])
  const dryness = useRef(1)
  const shape = streetTree(index)
  const height = canopyCentreHeight(shape)
  const radius = shape.canopyRadius

  useFrame(() => {
    const { grown, site: served, work, due, time } = state.current
    const growth = siteGrowth(grown, index, count)
    const owed = due[index] ?? 1
    // Under way the crown greens with the water; it never turns drier while it is watered.
    dryness.current =
      !isStatic && served === index ? Math.min(dryness.current, 1 - wateringOf(work)) : owed
    const health = 1 - crownDryness(dryness.current)

    if (pit.current) {
      const laid = easeOut(growth / PIT_SHARE)
      pit.current.visible = laid > 0.01
      pit.current.scale.set(Math.max(0.001, laid), 1, Math.max(0.001, laid))
    }
    if (tree.current) {
      const up = easeOut((growth - PIT_SHARE) / (1 - PIT_SHARE))
      tree.current.visible = up > 0.01
      tree.current.scale.setScalar(Math.max(0.001, up))
    }
    lobeMaterials.current.forEach((material, lobe) => {
      if (material) crownColor(dryness.current, lobe > 0, material.color)
    })
    if (crown.current) {
      // A thirsty crown is a little smaller and hangs lower.
      crown.current.scale.setScalar(0.88 + 0.12 * health)
      crown.current.position.y = height - (1 - health) * 0.35
      crown.current.rotation.z = isStatic ? 0 : Math.sin(time * 0.9 + index) * 0.025
    }
  })

  return (
    <group position={[site.at[0], 0, site.at[1]]}>
      <group ref={pit} visible={false}>
        <mesh
          geometry={unitCylinder}
          position={[0, treePit.kerbHeight / 2, 0]}
          scale={[treePit.radius, treePit.kerbHeight, treePit.radius]}
        >
          <meshLambertMaterial color={pitColors.kerb} />
        </mesh>
        <mesh
          geometry={unitCylinder}
          position={[0, treePit.kerbHeight + treePit.soilHeight / 2, 0]}
          scale={[
            treePit.radius - treePit.kerbWidth,
            treePit.soilHeight,
            treePit.radius - treePit.kerbWidth,
          ]}
        >
          <meshLambertMaterial color={pitColors.soil} />
        </mesh>
      </group>
      <group ref={tree} position={[0, PIT_TOP, 0]} visible={false}>
        <mesh position={[0, shape.trunkHeight / 2 - PIT_TOP, 0]}>
          <cylinderGeometry args={[0.22, 0.32, shape.trunkHeight, 8]} />
          <meshLambertMaterial color={townColors.trunk} flatShading />
        </mesh>
        <group ref={crown} position={[0, height - PIT_TOP, 0]}>
          {lobes.map((lobe, lobeIndex) => (
            <mesh
              key={lobe.at.join()}
              geometry={unitLobe}
              position={[
                lobe.at[0] * radius * shape.mirror,
                lobe.at[1] * radius,
                lobe.at[2] * radius,
              ]}
              scale={lobe.radius * radius}
            >
              <meshLambertMaterial
                ref={(material) => {
                  lobeMaterials.current[lobeIndex] = material
                }}
                flatShading
              />
            </mesh>
          ))}
        </group>
      </group>
    </group>
  )
}

const PROBE_REST = PIT_TOP + 0.12
const PROBE_DROP = 4.5
// The camera looks along -(1, 1, 1): falling in along that axis keeps the drop
// on screen as it is but takes it past the crown instead of through it.
const PROBE_LEAD = 20

interface ProbeProps {
  site: TownSite
  count: number
  state: RefObject<TownModuleState>
  isStatic: boolean
}

/** The sensor in the first site's pit, with its rings and pin, once the tree stands. */
function Probe({ site, count, state, isStatic }: ProbeProps) {
  const body = useRef<Group>(null)
  const x = site.at[0] + probeOffset[0]
  const z = site.at[1] + probeOffset[1]
  const drop = () => {
    const { sensor, grown } = state.current
    return Math.min(sensor, siteGrowth(grown, 0, count))
  }

  useFrame(() => {
    if (!body.current) return
    const inserted = drop()
    const lift = (1 - inserted) ** 3
    body.current.visible = inserted > 0.01
    body.current.position.set(
      x + lift * PROBE_LEAD,
      PROBE_REST + lift * (PROBE_DROP + PROBE_LEAD),
      z + lift * PROBE_LEAD,
    )
  })

  return (
    <>
      <group ref={body} position={[x, PROBE_REST, z]} visible={false}>
        <mesh>
          <boxGeometry args={[0.6, 0.4, 0.6]} />
          <meshLambertMaterial color="#2B2E2B" />
        </mesh>
        <mesh position={[0, 0.24, 0]}>
          <boxGeometry args={[0.2, 0.08, 0.2]} />
          <meshBasicMaterial color={townColors.refill} />
        </mesh>
      </group>
      <SignalRings
        at={[x, PROBE_REST, z]}
        isStatic={isStatic}
        strength={() => {
          const inserted = drop()
          return inserted > 0.9 ? inserted : 0
        }}
      />
      <Pin
        at={site.at}
        height={pinHeight(streetTree(0))}
        isStatic={isStatic}
        look={() => {
          const { due, site: served, work } = state.current
          const tone = sensorTone(due[0] ?? 1, served === 0 ? work : null)
          return { tone, shown: drop() > 0.9, alarm: tone === 'alert' }
        }}
      />
    </>
  )
}

/** A tree in its pit at every site of the module, and the sensor at the first. */
export function Trees({ sites, state, isStatic }: TownPartProps) {
  const [first] = sites

  return (
    <>
      {sites.map((site, index) => (
        <StreetTreeAt
          key={`${site.at[0]},${site.at[1]}`}
          site={site}
          index={index}
          count={sites.length}
          state={state}
          isStatic={isStatic}
        />
      ))}
      {first && <Probe site={first} count={sites.length} state={state} isStatic={isStatic} />}
    </>
  )
}
