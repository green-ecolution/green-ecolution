import { useFrame } from '@react-three/fiber'
import { useRef } from 'react'
import type { Group } from 'three'
import { damp } from '@green-ecolution/module-kit/components/town/damp'
import { townColors } from '@green-ecolution/module-kit/components/town/palette'
import type { TownTruckProps } from '@green-ecolution/module-kit/components/town/types'
import { VehicleBase } from '@green-ecolution/module-kit/components/town/VehicleBase'
import { BARREL_LENGTH, BARREL_PITCH, MONITOR_AT, monitorYaw } from './waterJet'

const tankColors = {
  tank: '#F1F3EA',
  band: '#DDE2D2',
} as const

/** Pointing ahead while the vehicle drives. */
const MONITOR_REST = 0
const MONITOR_TURN_RATE = 8
const MAX_STEP = 0.1

const shortestTurn = (from: number, to: number) => {
  const full = 2 * Math.PI
  return ((((to - from + Math.PI) % full) + full) % full) - Math.PI
}

/** The tank body on the core's vehicle, with a monitor that turns to the tree it waters. */
export function Tanker({ sites, state, wheels, isStatic }: TownTruckProps) {
  const monitor = useRef<Group>(null)

  useFrame((_, delta) => {
    const turret = monitor.current
    if (!turret) return
    const { site } = state.current
    const served = site === null ? undefined : sites[site]
    const goal = served ? monitorYaw(served) : MONITOR_REST
    const now = turret.rotation.y
    turret.rotation.y = isStatic
      ? goal
      : damp(now, now + shortestTurn(now, goal), MONITOR_TURN_RATE, Math.min(delta, MAX_STEP))
  })

  return (
    <VehicleBase wheels={wheels}>
      <mesh position={[0, 2.75, -1.2]} rotation={[Math.PI / 2, 0, 0]}>
        <cylinderGeometry args={[1.55, 1.55, 6.4, 24]} />
        <meshLambertMaterial color={tankColors.tank} />
      </mesh>

      {[-3.5, -1.2, 1.1].map((z) => (
        <mesh key={z} position={[0, 2.75, z]} rotation={[Math.PI / 2, 0, 0]}>
          <cylinderGeometry args={[1.62, 1.62, 0.28, 24]} />
          <meshLambertMaterial color={townColors.vehicleBody} />
        </mesh>
      ))}

      <mesh position={[0, 2.75, -4.45]} rotation={[Math.PI / 2, 0, 0]}>
        <cylinderGeometry args={[1.35, 1.55, 0.3, 24]} />
        <meshLambertMaterial color={tankColors.band} />
      </mesh>

      <mesh position={[0, 4.4, -1.2]}>
        <cylinderGeometry args={[0.4, 0.4, 0.35, 12]} />
        <meshLambertMaterial color={townColors.vehicleBody} />
      </mesh>

      <mesh position={[1.35, 1.75, -1.2]}>
        <boxGeometry args={[0.35, 0.5, 5.6]} />
        <meshLambertMaterial color={townColors.vehicleTrim} />
      </mesh>

      <mesh position={[MONITOR_AT.x, MONITOR_AT.y - 0.25, MONITOR_AT.z]}>
        <cylinderGeometry args={[0.3, 0.36, 0.6, 12]} />
        <meshLambertMaterial color={townColors.vehicleBody} />
      </mesh>
      <group ref={monitor} position={[MONITOR_AT.x, MONITOR_AT.y, MONITOR_AT.z]}>
        {/* Tipped from upright towards +z, so it points ahead and up by the pitch. */}
        <mesh
          position={[
            0,
            (Math.sin(BARREL_PITCH) * BARREL_LENGTH) / 2,
            (Math.cos(BARREL_PITCH) * BARREL_LENGTH) / 2,
          ]}
          rotation={[Math.PI / 2 - BARREL_PITCH, 0, 0]}
        >
          <cylinderGeometry args={[0.17, 0.22, BARREL_LENGTH, 10]} />
          <meshLambertMaterial color={townColors.vehicleTrim} />
        </mesh>
      </group>
    </VehicleBase>
  )
}
