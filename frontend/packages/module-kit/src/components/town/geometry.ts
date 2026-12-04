import {
  BoxGeometry,
  BufferAttribute,
  CircleGeometry,
  Color,
  CylinderGeometry,
  ExtrudeGeometry,
  IcosahedronGeometry,
  Matrix4,
  Shape,
  type BufferGeometry,
} from 'three'
import { mergeGeometries } from 'three/examples/jsm/utils/BufferGeometryUtils.js'

export function roundedSlab(width: number, depth: number, radius: number, height: number) {
  const shape = new Shape()
  const minX = -width / 2
  const minZ = -depth / 2
  const maxX = width / 2
  const maxZ = depth / 2

  shape.moveTo(minX + radius, minZ)
  shape.lineTo(maxX - radius, minZ)
  shape.quadraticCurveTo(maxX, minZ, maxX, minZ + radius)
  shape.lineTo(maxX, maxZ - radius)
  shape.quadraticCurveTo(maxX, maxZ, maxX - radius, maxZ)
  shape.lineTo(minX + radius, maxZ)
  shape.quadraticCurveTo(minX, maxZ, minX, maxZ - radius)
  shape.lineTo(minX, minZ + radius)
  shape.quadraticCurveTo(minX, minZ, minX + radius, minZ)

  // extruded along z, then laid flat so the slab rises from y = 0 to height
  const geometry = new ExtrudeGeometry(shape, { depth: height, bevelEnabled: false })
  geometry.rotateX(-Math.PI / 2)
  return geometry
}

export const unitBox = new BoxGeometry(1, 1, 1)
export const unitCylinder = new CylinderGeometry(1, 1, 1, 16)
export const unitDisc = new CircleGeometry(1, 24).rotateX(-Math.PI / 2)
export const unitLobe = new IcosahedronGeometry(1, 1)

export function placed(
  at: readonly [number, number, number],
  scale: readonly [number, number, number],
) {
  return new Matrix4().makeTranslation(...at).multiply(new Matrix4().makeScale(...scale))
}

/** A copy of one part, put where it belongs and carrying its colour per vertex. */
export function painted(geometry: BufferGeometry, matrix: Matrix4, color: string): BufferGeometry {
  const moved = geometry.clone().applyMatrix4(matrix)
  // mergeGeometries refuses a mixed set, and the canopy lobes come off a
  // polyhedron, which three builds without an index.
  const part = moved.index ? moved.toNonIndexed() : moved
  const tint = new Color(color)
  const colors = new Float32Array(part.attributes.position.count * 3)

  for (let i = 0; i < colors.length; i += 3) {
    colors[i] = tint.r
    colors[i + 1] = tint.g
    colors[i + 2] = tint.b
  }

  part.setAttribute('color', new BufferAttribute(colors, 3))
  return part
}

export function merged(parts: BufferGeometry[]): BufferGeometry {
  const geometry = mergeGeometries(parts)

  if (!geometry) {
    throw new Error('the geometry could not be merged')
  }

  return geometry
}
