import { useFrame } from '@react-three/fiber'
import { useRef } from 'react'
import { DoubleSide, type Mesh, type MeshBasicMaterial } from 'three'
import { townColors } from './palette'

const RING_COUNT = 3

interface RingsProps {
  at: readonly [number, number, number]
  /** Asked every frame; 0 hides the rings. */
  strength: () => number
  isStatic: boolean
}

export function SignalRings({ at, strength, isStatic }: RingsProps) {
  const rings = useRef<(Mesh | null)[]>([])

  useFrame(({ clock }) => {
    const power = strength()
    const time = isStatic ? 0.35 : clock.getElapsedTime() * 0.55

    rings.current.forEach((ring, index) => {
      if (!ring) return
      const phase = (time + index / RING_COUNT) % 1
      ring.visible = power > 0
      ring.position.y = at[1] + 0.6 + phase * 3.2
      ring.scale.setScalar(0.7 + phase * 1.5)
      ;(ring.material as MeshBasicMaterial).opacity = power * (1 - phase)
    })
  })

  return (
    <>
      {Array.from({ length: RING_COUNT }, (_, index) => (
        <mesh
          key={index}
          ref={(node) => {
            rings.current[index] = node
          }}
          position={[at[0], at[1], at[2]]}
          rotation={[-Math.PI / 2, 0, 0]}
          visible={false}
          renderOrder={1}
        >
          <ringGeometry args={[0.8, 1.1, 32]} />
          {/* Drawn over whatever stands below, which would otherwise hide most of each ring. */}
          <meshBasicMaterial
            color={townColors.refillCabinet}
            transparent
            opacity={0}
            depthTest={false}
            depthWrite={false}
            side={DoubleSide}
          />
        </mesh>
      ))}
    </>
  )
}
