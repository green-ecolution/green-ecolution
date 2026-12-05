import { useTranslation } from 'react-i18next'
import { Badge } from '@green-ecolution/ui'
import EntityDetailHeader from '@green-ecolution/module-kit/components/general/EntityDetailHeader'
import EntityDetailActions from '@green-ecolution/module-kit/components/general/detail/EntityDetailActions'
import TreeKpiRow from './TreeKpiRow'
import TreeLocationCard from './TreeLocationCard'
import TreeClusterCard from './TreeClusterCard'
import TreeSensorCard from './TreeSensorCard'
import TreeMasterDataCard from './TreeMasterDataCard'
import { useWateringStatusDetails } from '../../hooks/details/useDetailsForWateringStatus'
import { treeApi, type Tree, type TreeCluster } from '../../api/client'
import { irrigationRoots } from '../../api/queries'
import { queryRoots } from '@green-ecolution/module-kit/api/queries'

interface TreeDashboardProps {
  tree: Tree
  treeCluster?: TreeCluster
}

const TreeDashboard = ({ tree, treeCluster }: TreeDashboardProps) => {
  const { t } = useTranslation(['tree', 'common'])
  // A tree inside a group moves with its group, the backend refuses it alone.
  const transferBlockedReason = tree.treeClusterId
    ? treeCluster
      ? t('detail.transferBlockedInCluster', { name: treeCluster.name })
      : t('detail.transferBlockedInUnknownCluster')
    : undefined
  const getWateringStatusDetails = useWateringStatusDetails()
  const wateringStatus = getWateringStatusDetails(tree.wateringStatus)

  return (
    <>
      <EntityDetailHeader
        backLink={{ link: { to: '/trees' }, label: t('detail.backToList') }}
        title={<>{t('detail.title', { number: tree.number })}</>}
        badge={<Badge variant={wateringStatus.color}>{wateringStatus.label}</Badge>}
        actions={
          <EntityDetailActions
            edit={{
              link: { to: '/map/tree/edit/$treeId', params: { treeId: String(tree.id) } },
              label: t('detail.editLink'),
              permission: 'tree:update',
            }}
            transfer={{
              permission: 'tree:update',
              organizationId: tree.organizationId,
              run: (organizationId) =>
                treeApi.transferTree({ treeId: tree.id, transferRequest: { organizationId } }),
              // An attached sensor moves along with the tree.
              invalidates: [...irrigationRoots.tree, ...queryRoots.sensor],
              blockedReason: transferBlockedReason,
              texts: {
                dialogTitle: t('detail.transferDialogTitle', { number: tree.number }),
                dialogDescription: t('detail.transferDialogDescription'),
                success: t('detail.transferSuccessToast'),
                error: t('detail.transferErrorToast'),
              },
            }}
          />
        }
      >
        <p className="mb-4 text-dark-600">
          {tree.species} ·{' '}
          {treeCluster
            ? `${treeCluster.name} · ${treeCluster.address}`
            : t('detail.noClusterAssigned')}
        </p>
        {tree.description && <p>{tree.description}</p>}
      </EntityDetailHeader>

      <div className="mt-10 flex flex-col gap-6">
        <TreeKpiRow tree={tree} />
        <div className="grid gap-6 md:grid-cols-2">
          <div className="flex flex-col gap-6">
            <TreeLocationCard tree={tree} />
            <TreeClusterCard tree={tree} treeCluster={treeCluster} />
          </div>
          <div className="flex flex-col gap-6">
            <TreeSensorCard tree={tree} />
            <TreeMasterDataCard tree={tree} />
          </div>
        </div>
      </div>
    </>
  )
}

export default TreeDashboard
