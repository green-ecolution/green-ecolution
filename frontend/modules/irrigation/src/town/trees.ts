import { PIN_POST } from '@green-ecolution/module-kit/components/town/pinSize'
import type { GroundPoint } from '@green-ecolution/module-kit/components/town/path'

export const pitColors = {
  soil: '#A8906E',
  kerb: '#D8DBCB',
} as const

// Smaller than the landing page's pit: a site stands five units off the middle
// of its road, and a wider pit would run onto the pavement.
export const treePit = {
  radius: 1.5,
  kerbWidth: 0.25,
  kerbHeight: 0.18,
  soilHeight: 0.1,
} as const

export const PIT_TOP = treePit.kerbHeight + treePit.soilHeight

export interface StreetTree {
  trunkHeight: number
  canopyRadius: number
  /** Every other crown is mirrored, so a row of them does not read as copies. */
  mirror: 1 | -1
}

export function streetTree(index: number): StreetTree {
  return {
    trunkHeight: 2.1 + (index % 3) * 0.3,
    canopyRadius: 1.55 + ((index * 2) % 3) * 0.15,
    mirror: index % 2 === 0 ? 1 : -1,
  }
}

export const canopyCentreHeight = (tree: StreetTree) => tree.trunkHeight + tree.canopyRadius * 0.65

export const pinHeight = (tree: StreetTree) =>
  canopyCentreHeight(tree) + tree.canopyRadius + PIN_POST + 0.2

export interface Lobe {
  at: readonly [number, number, number]
  radius: number
}

/** A crown of four lobes around the body; the first is the body. */
export const lobes: readonly Lobe[] = [
  { at: [0, 0, 0], radius: 1 },
  { at: [0.55, -0.2, 0.35], radius: 0.7 },
  { at: [-0.5, -0.15, -0.4], radius: 0.65 },
  { at: [0.1, 0.55, -0.15], radius: 0.6 },
]

const clamp01 = (value: number) => Math.min(1, Math.max(0, value))

// Each site starts a little after the one before, and every one takes the same share to grow.
const GROW_SHARE = 0.5

/** How far the tree at `index` has come up while the module's objects come up as `grown`. */
export function siteGrowth(grown: number, index: number, count: number): number {
  if (count <= 1) return clamp01(grown)
  const start = (index / (count - 1)) * (1 - GROW_SHARE)
  return clamp01((grown - start) / GROW_SHARE)
}

/** In the first site's pit, on the side that faces the camera. */
export const probeOffset: GroundPoint = [0.75, 0.45]
