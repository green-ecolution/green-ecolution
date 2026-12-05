import { useFrame } from '@react-three/fiber'
import { useRef } from 'react'
import type { Group, Mesh, MeshBasicMaterial } from 'three'
import type { TownPartProps } from '@green-ecolution/module-kit/components/town/types'
import { PIT_TOP, treePit } from './trees'
import {
  jetArcFor,
  jetGeometry,
  jetSpan,
  shapeJet,
  WATER,
  WATER_GLINT,
  wateringOf,
} from './waterJet'

// Reshaped every frame; a town has one watering truck.
const jet = jetGeometry()
const WET_RADIUS = treePit.radius - treePit.kerbWidth
const WET_OPACITY = 0.45
/** Share of the time between two visits a watered pit takes to dry. */
const DRYING = 0.25

interface Drop {
  turn: number
  reach: number
  height: number
  offset: number
}

// Spread round the impact by the golden angle, so no two fly the same way.
const drops: Drop[] = Array.from({ length: 7 }, (_, index) => ({
  turn: index * 2.4,
  reach: 0.4 + ((index * 0.618) % 1) * 0.4,
  height: 0.3 + ((index * 0.382) % 1) * 0.4,
  offset: (index * 0.447) % 1,
}))

/** The jet from the monitor into the pit, its splash and ripple, and the pits it leaves wet. */
export function Watering({ sites, state, isStatic }: TownPartProps) {
  const stream = useRef<Mesh>(null)
  const splash = useRef<Group>(null)
  const ripple = useRef<Mesh>(null)
  const rippleMaterial = useRef<MeshBasicMaterial>(null)
  const wetMaterials = useRef<(MeshBasicMaterial | null)[]>([])
  const arcs = sites.map(jetArcFor)

  useFrame(() => {
    const { site, work, due, time } = state.current
    const arc = site === null ? undefined : arcs[site]
    const watering = arc ? wateringOf(work) : 0
    const { tail, head } = jetSpan(watering)
    const clock = isStatic ? 0 : time
    const isLanding = !isStatic && arc !== undefined && head >= 1 && tail < 1

    if (stream.current) {
      stream.current.visible = !isStatic && arc !== undefined && head > tail
      if (arc && stream.current.visible) shapeJet(jet, arc, tail, head, clock)
    }
    if (splash.current) {
      splash.current.visible = isLanding
      if (arc && isLanding) {
        splash.current.position.copy(arc.to)
        splash.current.children.forEach((drop, index) => {
          const { turn, reach, height, offset } = drops[index]
          const flight = (clock * 1.6 + offset) % 1
          drop.position.set(
            Math.cos(turn) * reach * flight,
            0.08 + height * 4 * flight * (1 - flight),
            Math.sin(turn) * reach * flight,
          )
          drop.scale.setScalar(1 - 0.6 * flight)
        })
      }
    }
    if (ripple.current && rippleMaterial.current) {
      const wave = (clock * 0.9) % 1
      const pit = site === null ? undefined : sites[site]
      ripple.current.visible = isLanding && pit !== undefined
      if (pit) ripple.current.position.set(pit.at[0], PIT_TOP + 0.04, pit.at[1])
      ripple.current.scale.setScalar(0.5 + wave * 1.2)
      rippleMaterial.current.opacity = 0.6 * (1 - wave)
    }
    wetMaterials.current.forEach((material, index) => {
      if (!material) return
      const wetness = isStatic
        ? 0
        : site === index
          ? watering
          : Math.max(0, 1 - (due[index] ?? 1) / DRYING)
      material.opacity = wetness * WET_OPACITY
      material.visible = wetness > 0.01
    })
  })

  return (
    <>
      {/* Reshaped every frame, so the bounds it was created with say nothing. */}
      <mesh ref={stream} geometry={jet} visible={false} frustumCulled={false}>
        <meshBasicMaterial vertexColors transparent depthWrite={false} />
      </mesh>
      <group ref={splash} visible={false}>
        {drops.map((drop) => (
          <mesh key={drop.turn}>
            <icosahedronGeometry args={[0.14, 0]} />
            <meshBasicMaterial color={WATER_GLINT} transparent opacity={0.9} depthWrite={false} />
          </mesh>
        ))}
      </group>
      {sites.map(({ at: [x, z] }, index) => (
        <mesh key={`${x},${z}`} position={[x, PIT_TOP + 0.02, z]} rotation={[-Math.PI / 2, 0, 0]}>
          <circleGeometry args={[WET_RADIUS, 32]} />
          <meshBasicMaterial
            ref={(material) => {
              wetMaterials.current[index] = material
            }}
            color={WATER}
            transparent
            opacity={0}
            visible={false}
            depthWrite={false}
          />
        </mesh>
      ))}
      <mesh ref={ripple} rotation={[-Math.PI / 2, 0, 0]} visible={false}>
        <ringGeometry args={[0.55, 0.72, 32]} />
        <meshBasicMaterial
          ref={rippleMaterial}
          color={WATER}
          transparent
          opacity={0}
          depthWrite={false}
        />
      </mesh>
    </>
  )
}
