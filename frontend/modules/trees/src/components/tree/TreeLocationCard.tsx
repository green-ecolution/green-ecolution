import { Suspense, useMemo } from 'react'
import { useTranslation } from 'react-i18next'
import { Card, CardContent, CardHeader, CardTitle } from '@green-ecolution/ui'
import MapPreview from '@green-ecolution/module-kit/components/map-gl/MapPreview'
import GeneralLink from '@green-ecolution/module-kit/components/general/links/GeneralLink'
import ContributedMapLayers from '@green-ecolution/module-kit/components/general/objects/ContributedMapLayers'
import useTreeMarkerLayer, { type TreeMarkerPoint } from '../map-gl/layers/useTreeMarkerLayer'
import type { Tree } from '../../api/client'
import { treeObject } from '../../lib/targets'

interface TreeLocationCardProps {
  tree: Tree
}

const MARKER_LAYER = 'tree-detail-marker'

const TreeMarkerLayer = ({ tree }: { tree: Tree }) => {
  const trees = useMemo<TreeMarkerPoint[]>(
    () => [{ id: tree.id, longitude: tree.longitude, latitude: tree.latitude }],
    [tree.id, tree.longitude, tree.latitude],
  )
  useTreeMarkerLayer({ trees, id: MARKER_LAYER, interactive: false })
  return <ContributedMapLayers object={treeObject} ids={[tree.id]} beforeId={MARKER_LAYER} />
}

const TreeLocationCard = ({ tree }: TreeLocationCardProps) => {
  const { t } = useTranslation('trees')

  return (
    <Card variant="outlined">
      <CardHeader>
        <CardTitle>{t('locationCard.title')}</CardTitle>
      </CardHeader>
      <CardContent className="flex flex-col gap-4">
        <MapPreview
          center={[tree.longitude, tree.latitude]}
          zoom={18}
          ariaLabel={t('locationCard.mapAriaLabel')}
          className="h-56"
        >
          <Suspense fallback={null}>
            <TreeMarkerLayer tree={tree} />
          </Suspense>
        </MapPreview>
        <GeneralLink
          link={{
            to: '/map',
            search: {
              lat: tree.latitude,
              lng: tree.longitude,
              zoom: 18,
              tree: tree.id,
            },
          }}
          label={t('locationCard.viewOnMapLabel')}
        />
      </CardContent>
    </Card>
  )
}

export default TreeLocationCard
