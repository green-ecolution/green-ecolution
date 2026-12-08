import { useState } from 'react'
import { treesRoots } from '@green-ecolution/module-trees/public'
import { irrigationRoots } from '../../api/queries'
import { clusterTarget } from '../../lib/targets'
import { useTranslation } from 'react-i18next'
import ClusterKpiRow from './ClusterKpiRow'
import ClusterWaterSupplyChart from './ClusterWaterSupplyChart'
import ClusterWateringHistory from './ClusterWateringHistory'
import ClusterLocationCard from './ClusterLocationCard'
import ClusterSensorCard from './ClusterSensorCard'
import ClusterTreeList from './ClusterTreeList'
import ClusterMasterDataCard from './ClusterMasterDataCard'
import CommentsSection from '@green-ecolution/module-kit/components/comments/CommentsSection'
import EntityDetailHeader from '@green-ecolution/module-kit/components/general/EntityDetailHeader'
import EntityDetailActions from '@green-ecolution/module-kit/components/general/detail/EntityDetailActions'
import { unknownStatusReasons } from './clusterStatusReason'
import { useWateringStatusDetails } from '../../hooks/details/useDetailsForWateringStatus'
import {
  Alert,
  AlertIcon,
  AlertContent,
  AlertTitle,
  AlertDescription,
  Badge,
} from '@green-ecolution/ui'
import { clusterApi, type Tree, type TreeCluster } from '../../api/client'
import { queryRoots } from '@green-ecolution/module-kit/api/queries'

interface TreeClusterDashboardProps {
  treecluster: TreeCluster
  /** The cluster's trees with their sensors. */
  members: Tree[]
}

const TreeClusterDashboard = ({ treecluster, members }: TreeClusterDashboardProps) => {
  const { t } = useTranslation('treecluster')
  const getWateringStatusDetails = useWateringStatusDetails()
  const wateringStatus = getWateringStatusDetails(treecluster.wateringStatus)
  const trees = treecluster.trees ?? []
  const hasSensors = members.some((tree) => tree.sensor)
  // Only the calibration window depends on it, so a stale year cannot mislead.
  const [currentYear] = useState(() => new Date().getFullYear())
  const statusReasons = unknownStatusReasons({ ...treecluster, trees: members }, currentYear, t)

  return (
    <>
      <EntityDetailHeader
        backLink={{ link: { to: '/treecluster' }, label: t('dashboard.backToList') }}
        title={<>{t('dashboard.title', { name: treecluster.name })}</>}
        badge={<Badge variant={wateringStatus.color}>{wateringStatus.label}</Badge>}
        actions={
          <EntityDetailActions
            edit={{
              link: {
                to: '/map/treecluster/edit/$treeclusterId',
                params: { treeclusterId: treecluster.id.toString() },
              },
              label: t('dashboard.editLink'),
              permission: 'tree_cluster:update',
            }}
            transfer={{
              permission: 'tree_cluster:update',
              organizationId: treecluster.organizationId,
              run: (organizationId) =>
                clusterApi.transferCluster({
                  clusterId: treecluster.id.toString(),
                  transferRequest: { organizationId },
                }),
              // The trees and their sensors move along with the cluster.
              invalidates: [...irrigationRoots.cluster, ...treesRoots.tree, ...queryRoots.sensor],
              texts: {
                dialogTitle: t('dashboard.transferDialogTitle', { name: treecluster.name }),
                dialogDescription: t('dashboard.transferDialogDescription'),
                success: t('dashboard.transferSuccessToast'),
                error: t('dashboard.transferErrorToast'),
              },
            }}
            remove={{
              permission: 'tree_cluster:delete',
              run: () => clusterApi.deleteCluster({ clusterId: treecluster.id.toString() }),
              leaveTo: { to: '/treecluster', search: { page: 1 } },
              // Deleting a cluster walks its trees out of it.
              invalidates: [...irrigationRoots.cluster, ...treesRoots.tree],
              texts: {
                menuItem: t('dashboard.deleteMenuItem'),
                dialogTitle: t('dashboard.deleteDialogTitle'),
                dialogDescription: t('dashboard.deleteDialogDescription'),
                success: t('dashboard.deleteSuccessToast'),
                error: t('dashboard.deleteErrorToast'),
              },
            }}
          />
        }
      >
        <p className="mb-4 text-dark-600">
          {t('dashboard.infoLine', {
            address: treecluster.address,
            region: treecluster.region?.name ?? '—',
            treeCount: t('dashboard.treeCount', { count: trees.length }),
          })}
        </p>
        {treecluster.description && <p className="mb-4">{treecluster.description}</p>}
        {trees.length === 0 && (
          <Alert variant="destructive" className="flex gap-4">
            <AlertIcon variant="destructive" />
            <AlertContent>
              <AlertTitle>{t('dashboard.noTreesTitle')}</AlertTitle>
              <AlertDescription>{t('dashboard.noTreesDescription')}</AlertDescription>
            </AlertContent>
          </Alert>
        )}
      </EntityDetailHeader>

      {statusReasons.length > 0 && (
        <Alert variant="info" className="mt-6 flex w-full gap-4">
          <AlertIcon variant="info" />
          <AlertContent>
            <AlertTitle>{t('unknownStatus.title')}</AlertTitle>
            {statusReasons.length === 1 ? (
              <AlertDescription>{statusReasons[0].text}</AlertDescription>
            ) : (
              <>
                <AlertDescription>{t('unknownStatus.multipleReasonsNote')}</AlertDescription>
                <ul className="list-disc space-y-1 pl-5 text-sm leading-relaxed text-muted-foreground">
                  {statusReasons.map((reason) => (
                    <li key={reason.key}>{reason.text}</li>
                  ))}
                </ul>
              </>
            )}
          </AlertContent>
        </Alert>
      )}

      {/* min-w-0: grid items must shrink below the chart svg's explicit width,
          otherwise Recharts locks the page wider than small viewports. */}
      <div className="mt-10 grid gap-6 xl:grid-cols-[2fr_1fr]">
        <div className="flex min-w-0 flex-col gap-6">
          <ClusterKpiRow treecluster={treecluster} members={members} />
          <ClusterWaterSupplyChart clusterId={treecluster.id} hasSensors={hasSensors} />
          <ClusterWateringHistory clusterId={treecluster.id} />
          <CommentsSection
            subject={{ kind: 'target', target: clusterTarget(treecluster.id.toString()) }}
          />
        </div>
        <div className="flex min-w-0 flex-col gap-6">
          <ClusterLocationCard treecluster={treecluster} />
          <ClusterSensorCard trees={members} />
          <ClusterTreeList trees={members} />
          <ClusterMasterDataCard treecluster={treecluster} />
        </div>
      </div>
    </>
  )
}

export default TreeClusterDashboard
