import { Suspense, useMemo } from 'react'
import type { LngLatBoundsLike } from 'maplibre-gl'
import { useTranslation } from 'react-i18next'
import { Card, CardContent, CardHeader, CardTitle } from '@green-ecolution/ui'
import MapPreview from '@green-ecolution/module-kit/components/map-gl/MapPreview'
import useClusterBoundaryLayer from '../map-gl/layers/useClusterBoundaryLayer'
import { useTreeMarkerLayer, type TreeMarkerPoint } from '@green-ecolution/module-trees/public'
import { wateringStatusColoring } from '../../lib/mapStyle'
import GeneralLink from '@green-ecolution/module-kit/components/general/links/GeneralLink'
import type { Tree, TreeCluster } from '../../api/client'

interface ClusterLocationCardProps {
  treecluster: TreeCluster
}

const ClusterBoundaryLayer = ({ clusterId }: { clusterId: string }) => {
  useClusterBoundaryLayer({ clusterIds: [clusterId], interactive: false })
  return null
}

const ClusterTreesLayer = ({ trees }: { trees: Tree[] }) => {
  const points = useMemo<TreeMarkerPoint[]>(
    () =>
      trees.map((tree) => ({
        id: tree.id,
        longitude: tree.longitude,
        latitude: tree.latitude,
        properties: { status: tree.wateringStatus },
      })),
    [trees],
  )
  useTreeMarkerLayer({
    trees: points,
    id: 'cluster-detail-trees',
    coloring: wateringStatusColoring,
    interactive: false,
  })
  return null
}

const clusterTreeBounds = (trees: Tree[]): LngLatBoundsLike | undefined => {
  if (trees.length < 2) return undefined
  const longitudes = trees.map((tree) => tree.longitude)
  const latitudes = trees.map((tree) => tree.latitude)
  return [
    [Math.min(...longitudes), Math.min(...latitudes)],
    [Math.max(...longitudes), Math.max(...latitudes)],
  ]
}

const ClusterLocationCard = ({ treecluster }: ClusterLocationCardProps) => {
  const { t } = useTranslation('treecluster')
  const trees = treecluster.trees
  const hasTrees = trees.length > 0
  const bounds = clusterTreeBounds(trees)

  return (
    <Card variant="outlined">
      <CardHeader>
        <CardTitle>{t('locationCard.title')}</CardTitle>
      </CardHeader>
      <CardContent className="flex flex-col gap-4">
        {hasTrees ? (
          <MapPreview
            center={bounds ? undefined : [treecluster.longitude, treecluster.latitude]}
            bounds={bounds}
            ariaLabel={t('locationCard.mapAriaLabel')}
            className="h-56"
          >
            {/* Boundary before markers: mount order controls layer stacking. */}
            <Suspense fallback={null}>
              <ClusterBoundaryLayer clusterId={treecluster.id} />
              <ClusterTreesLayer trees={trees} />
            </Suspense>
          </MapPreview>
        ) : (
          <p className="flex h-56 items-center justify-center rounded-2xl border border-dark-100 bg-dark-50/40 text-center text-sm text-muted-foreground">
            {t('locationCard.noTreesNotice')}
          </p>
        )}
        {hasTrees && (
          <GeneralLink
            link={{
              to: '/map',
              search: {
                lat: treecluster.latitude,
                lng: treecluster.longitude,
                zoom: 16,
                cluster: treecluster.id,
              },
            }}
            label={t('locationCard.viewOnMapLabel')}
          />
        )}
      </CardContent>
    </Card>
  )
}

export default ClusterLocationCard
