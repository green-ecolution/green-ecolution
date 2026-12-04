const clamp01 = (value: number) => Math.min(1, Math.max(0, value))

/** Fast at first, settling at the end; values outside 0 to 1 are clamped. */
export const easeOut = (t: number) => 1 - (1 - clamp01(t)) ** 3

// Each site starts a little after the one before, and every one takes the same share to grow.
const GROW_SHARE = 0.5

/** How far the object at `index` of `count` sites has come up while the module's objects come up as `grown`. */
export function siteGrowth(grown: number, index: number, count: number): number {
  if (count <= 1) return clamp01(grown)
  const start = (index / (count - 1)) * (1 - GROW_SHARE)
  return clamp01((grown - start) / GROW_SHARE)
}
