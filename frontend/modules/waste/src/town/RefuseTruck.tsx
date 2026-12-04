import { ExtrudeGeometry, Shape, Vector2 } from 'three'
import type { TownTruckProps } from '@green-ecolution/module-kit/components/town/types'
import { VehicleBase } from '@green-ecolution/module-kit/components/town/VehicleBase'

const refuseColors = {
  body: '#E9ECE0',
  tail: '#E07B39',
  frame: '#2B3A2A',
} as const

// A side view (z towards the front, y up) drawn across the truck's width.
function sideProfile(outline: readonly (readonly [number, number])[], width: number) {
  const shape = new Shape(outline.map(([z, y]) => new Vector2(z, y)))
  const geometry = new ExtrudeGeometry(shape, { depth: width, bevelEnabled: false })
  geometry.rotateY(-Math.PI / 2)
  geometry.translate(width / 2, 0, 0)
  return geometry
}

const refuseTail = sideProfile(
  [
    [-2.7, 1.3],
    [-2.7, 5.05],
    [-3.5, 5.05],
    [-4.85, 3.85],
    [-5.1, 2.55],
    [-5.75, 2.25],
    [-5.75, 1.45],
    [-4.9, 1.3],
  ],
  3.45,
)

/** The box body and the orange tailgate on the core's vehicle. */
export function RefuseTruck({ wheels }: TownTruckProps) {
  return (
    <VehicleBase wheels={wheels}>
      <mesh position={[0, 3.15, -0.3]}>
        <boxGeometry args={[3.3, 3.2, 4.8]} />
        <meshLambertMaterial color={refuseColors.body} />
      </mesh>
      <mesh geometry={refuseTail}>
        <meshLambertMaterial color={refuseColors.tail} />
      </mesh>
      <mesh position={[0, 1.85, -5.7]}>
        <boxGeometry args={[2.7, 0.55, 0.2]} />
        <meshLambertMaterial color={refuseColors.frame} />
      </mesh>
    </VehicleBase>
  )
}
