import { useEffect, useMemo } from 'react'
import { useQuery } from '@tanstack/react-query'
import type { ExpressionSpecification, GeoJSONSource, MapLayerMouseEvent } from 'maplibre-gl'
import type { FeatureCollection, Point } from 'geojson'
import type { TreeMarkerResponse } from '@green-ecolution/backend-client'
import { colorExpression } from '@green-ecolution/module-kit/components/map-gl/coloring'
import { useMaplibreMap } from '@green-ecolution/module-kit/components/map-gl/MapContext'
import useViewportBBox from '@green-ecolution/module-kit/components/map-gl/hooks/useViewportBBox'
import type { MapPoint } from '@green-ecolution/module-kit/components/map-gl/layers/usePointLayer'
import { usePointerCursor } from '@green-ecolution/module-kit/components/map-gl/layers/usePointerCursor'
import { registerMapImages } from '@green-ecolution/module-kit/components/map-gl/mapImages'
import { isMapAlive } from '@green-ecolution/module-kit/components/map-gl/mapReady'
import { useContributedColoring } from '@green-ecolution/module-kit/components/map-gl/objects/useContributedColoring'
import { setSourceData } from '@green-ecolution/module-kit/components/map-gl/setSourceData'
import { treeQueries } from '../../../api/queries'
import {
  CHECK_ICON,
  CHECK_ICON_IMAGE,
  LAYERS,
  neutralColoring,
  SOURCES,
  TREE_ICON,
  TREE_ICON_IMAGE,
} from '../../../lib/mapStyle'
import { treeObject } from '../../../lib/targets'

// Opacity of trees that belong to another organization.
const UNSELECTABLE_DIM: ExpressionSpecification = [
  'case',
  ['boolean', ['get', 'selectable'], true],
  1,
  0.3,
]

export interface ForeignTree {
  id: string
  organizationId: string
}

export interface UseSelectableTreeLayerOptions {
  selectedIds: string[]
  onToggle: (treeId: string) => void
  /** Trees of other organizations stay visible but unselectable, because a
   *  group must not mix organizations. Undefined makes everything
   *  selectable. */
  organizationId?: string
  /** Called instead of `onToggle` when a tree of another organization is
   *  clicked. Without it such a click does nothing. */
  onForeignTree?: (tree: ForeignTree) => void
}

type StateProperties = Map<string, MapPoint['properties']>

export const toFC = (
  trees: TreeMarkerResponse[],
  selected: Set<string>,
  organizationId?: string,
  stateProperties: StateProperties = new Map(),
): FeatureCollection<Point> => ({
  type: 'FeatureCollection',
  features: trees.map((t) => ({
    type: 'Feature',
    geometry: { type: 'Point', coordinates: [t.longitude, t.latitude] },
    properties: {
      ...stateProperties.get(t.id),
      id: t.id,
      selected: selected.has(t.id),
      organizationId: t.organizationId,
      selectable: !organizationId || t.organizationId === organizationId,
    },
  })),
})

const useSelectableTreeLayer = ({
  selectedIds,
  onToggle,
  organizationId,
  onForeignTree,
}: UseSelectableTreeLayerOptions) => {
  const map = useMaplibreMap()
  const bbox = useViewportBBox()
  // Deliberately unfiltered: foreign trees are drawn as dimmed context so the
  // map does not look empty when the chosen organization owns nothing here.
  const { data } = useQuery(treeQueries.markers({ bbox }))
  const { coloring, decorate } = useContributedColoring(
    treeObject,
    `${bbox.swLat},${bbox.swLng},${bbox.neLat},${bbox.neLng}`,
    neutralColoring,
  )
  const selectedSet = useMemo(() => new Set(selectedIds), [selectedIds])
  const trees = data?.data
  const stateProperties = useMemo<StateProperties>(
    () =>
      new Map(
        decorate(
          (trees ?? []).map(({ id, latitude, longitude }) => ({ id, latitude, longitude })),
        ).map(({ id, properties }) => [id, properties]),
      ),
    [decorate, trees],
  )

  useEffect(() => {
    if (!map.getSource(SOURCES.selectTrees)) {
      map.addSource(SOURCES.selectTrees, {
        type: 'geojson',
        data: { type: 'FeatureCollection', features: [] },
      })
    }
    if (!map.getLayer(LAYERS.selectTreePoints)) {
      map.addLayer({
        id: LAYERS.selectTreePoints,
        type: 'circle',
        source: SOURCES.selectTrees,
        paint: {
          'circle-radius': ['interpolate', ['linear'], ['zoom'], 13, 8, 17, 11, 22, 14],
          'circle-color': colorExpression(neutralColoring),
          'circle-stroke-width': 1.5,
          'circle-stroke-color': '#ffffff',
          // Foreign trees stay on the map as context, but visibly out of reach.
          'circle-opacity': UNSELECTABLE_DIM,
          'circle-stroke-opacity': UNSELECTABLE_DIM,
        },
      })
    }

    const ensureIconLayers = () => {
      // Unselected trees keep the leaf icon, but collision-managed so dense areas
      // declutter instead of overlapping; more icons appear as you zoom in.
      if (map.hasImage(TREE_ICON_IMAGE) && !map.getLayer(LAYERS.selectTreeIcon)) {
        map.addLayer({
          id: LAYERS.selectTreeIcon,
          type: 'symbol',
          source: SOURCES.selectTrees,
          filter: [
            'all',
            ['!', ['boolean', ['get', 'selected'], false]],
            ['boolean', ['get', 'selectable'], true],
          ],
          layout: {
            'icon-image': TREE_ICON_IMAGE,
            'icon-size': ['interpolate', ['linear'], ['zoom'], 13, 0.38, 17, 0.52, 22, 0.7],
            'icon-allow-overlap': true,
            'icon-ignore-placement': true,
          },
        })
      }
      // Selected trees show the check, always (selected ones are few).
      if (map.hasImage(CHECK_ICON_IMAGE) && !map.getLayer(LAYERS.selectTreeCheck)) {
        map.addLayer({
          id: LAYERS.selectTreeCheck,
          type: 'symbol',
          source: SOURCES.selectTrees,
          filter: ['boolean', ['get', 'selected'], false],
          layout: {
            'icon-image': CHECK_ICON_IMAGE,
            'icon-size': ['interpolate', ['linear'], ['zoom'], 13, 0.5, 17, 0.7, 22, 0.9],
            'icon-allow-overlap': true,
            'icon-ignore-placement': true,
          },
        })
      }
    }

    const cancelImages = registerMapImages(map, [TREE_ICON, CHECK_ICON], ensureIconLayers)

    return () => {
      cancelImages()
      if (!isMapAlive(map)) return
      for (const id of [LAYERS.selectTreeCheck, LAYERS.selectTreeIcon, LAYERS.selectTreePoints]) {
        if (map.getLayer(id)) map.removeLayer(id)
      }
      if (map.getSource(SOURCES.selectTrees)) map.removeSource(SOURCES.selectTrees)
    }
  }, [map])

  // A task's coloring arrives once the modules and its states are known.
  useEffect(() => {
    if (!isMapAlive(map) || !map.getLayer(LAYERS.selectTreePoints)) return
    map.setPaintProperty(LAYERS.selectTreePoints, 'circle-color', colorExpression(coloring))
  }, [map, coloring])

  useEffect(() => {
    if (!isMapAlive(map)) return
    setSourceData(
      map.getSource<GeoJSONSource>(SOURCES.selectTrees),
      toFC(trees ?? [], selectedSet, organizationId, stateProperties),
    )
  }, [map, trees, selectedSet, organizationId, stateProperties])

  usePointerCursor(LAYERS.selectTreePoints)

  useEffect(() => {
    const onClick = (e: MapLayerMouseEvent) => {
      const properties = e.features?.[0]?.properties
      if (!properties) return
      const id = properties.id as string
      if (properties.selectable === false) {
        onForeignTree?.({ id, organizationId: properties.organizationId as string })
        return
      }
      onToggle(id)
    }
    map.on('click', LAYERS.selectTreePoints, onClick)
    return () => {
      map.off('click', LAYERS.selectTreePoints, onClick)
    }
  }, [map, onToggle, onForeignTree])
}

export default useSelectableTreeLayer
