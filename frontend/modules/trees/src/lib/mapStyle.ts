import type { TreeMarkerResponse } from '@green-ecolution/backend-client'
import type { MapColoring } from '@green-ecolution/module-kit/components/map-gl/coloring'
import type { MapPoint } from '@green-ecolution/module-kit/components/map-gl/layers/usePointLayer'
import type { MapImage } from '@green-ecolution/module-kit/components/map-gl/mapImages'

// Below this zoom a task may show its own groups; at and above it the trees show one by one.
export const TREE_ZOOM_THRESHOLD = 17

export const SOURCES = {
  selectTrees: 'gec-select-trees',
} as const

export const LAYERS = {
  treePoints: 'gec-tree-points',
  selectTreePoints: 'gec-select-tree-points',
  selectTreeIcon: 'gec-select-tree-icon',
  selectTreeCheck: 'gec-select-tree-check',
} as const

// A click on this layer opens the tree, so it does not count as a background click.
export const INTERACTIVE_LAYERS = [LAYERS.treePoints] as const

// Brand green instead of the grey of an unknown state: a tree without a task is not unknown.
export const NEUTRAL_TREE_COLOR = '#486725'

// Without a task coloring the inventory only shows where the trees stand.
export const neutralColoring: MapColoring = {
  property: 'neutral',
  fallback: NEUTRAL_TREE_COLOR,
  groups: [],
}

export const treePoints = (trees: TreeMarkerResponse[], selectedId?: string): MapPoint[] =>
  trees.map((tree) => ({
    id: tree.id,
    latitude: tree.latitude,
    longitude: tree.longitude,
    properties: { number: tree.number },
    selected: tree.id === selectedId,
  }))

export const TREE_ICON_IMAGE = 'gec-tree-icon-image'

// White two-leaf tree glyph (from components/icons/Tree) rasterised for the
// symbol layer; the colored circle underneath carries the state.
const TREE_ICON_SVG = `<svg xmlns="http://www.w3.org/2000/svg" width="48" height="48" viewBox="0 0 24 24" fill="none"><path d="M3.5607 3.69226C10.4781 3.69246 12 6.66426 12 10.3114C12 6.66426 13.5219 3.69246 20.4393 3.69226C20.4017 7.31032 18.8328 11.5272 12 11.5272C5.16719 11.5272 3.59831 7.31032 3.5607 3.69226Z" stroke="#ffffff" stroke-width="2" stroke-linejoin="round"/><path d="M3.5607 12.6079C10.4781 12.6081 12 15.5799 12 19.2271C12 15.5799 13.5219 12.6081 20.4393 12.6079C20.4017 16.2259 18.8328 20.4428 12 20.4428C5.16719 20.4428 3.59831 16.2259 3.5607 12.6079Z" stroke="#ffffff" stroke-width="2" stroke-linejoin="round"/></svg>`

export const TREE_ICON: MapImage = {
  id: TREE_ICON_IMAGE,
  url: `data:image/svg+xml;charset=utf-8,${encodeURIComponent(TREE_ICON_SVG)}`,
}

export const CHECK_ICON_IMAGE = 'gec-check-icon-image'

// White check glyph shown on selected trees during selection.
const CHECK_ICON_SVG = `<svg xmlns="http://www.w3.org/2000/svg" width="48" height="48" viewBox="0 0 24 24" fill="none"><path d="M20 6 9 17l-5-5" stroke="#ffffff" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/></svg>`

export const CHECK_ICON: MapImage = {
  id: CHECK_ICON_IMAGE,
  url: `data:image/svg+xml;charset=utf-8,${encodeURIComponent(CHECK_ICON_SVG)}`,
}
