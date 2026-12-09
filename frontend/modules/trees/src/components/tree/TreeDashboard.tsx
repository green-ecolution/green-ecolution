import { useTranslation } from 'react-i18next'
import EntityDetailPage from '@green-ecolution/module-kit/components/general/detail/EntityDetailPage'
import ContributedBadges from '@green-ecolution/module-kit/components/general/objects/ContributedBadges'
import ContributedDetailSections from '@green-ecolution/module-kit/components/general/objects/ContributedDetailSections'
import { useContributedStates } from '@green-ecolution/module-kit/components/general/objects/useContributedStates'
import { useContributedInvalidations } from '@green-ecolution/module-kit/modules/objectContributions'
import { queryRoots } from '@green-ecolution/module-kit/api/queries'
import TreeLocationCard from './TreeLocationCard'
import TreeSensorCard from './TreeSensorCard'
import TreeMasterDataCard from './TreeMasterDataCard'
import { treeApi, type Tree } from '../../api/client'
import { treesRoots } from '../../api/roots'
import { treeObject } from '../../lib/targets'

interface TreeDashboardProps {
  tree: Tree
}

const TreeDashboard = ({ tree }: TreeDashboardProps) => {
  const { t } = useTranslation(['trees', 'common'])
  const states = useContributedStates(treeObject, [tree.id])
  const taskKeys = useContributedInvalidations(treeObject)

  return (
    <EntityDetailPage
      header={{
        backLink: { link: { to: '/trees' }, label: t('detail.backToList') },
        title: <>{t('detail.title', { number: tree.number })}</>,
        badge: <ContributedBadges object={treeObject} states={states} id={tree.id} />,
        children: (
          <>
            <p className="mb-4 text-dark-600">{tree.species}</p>
            {tree.description && <p>{tree.description}</p>}
          </>
        ),
      }}
      actions={{
        edit: {
          link: { to: '/map/trees/edit/$treeId', params: { treeId: tree.id } },
          label: t('detail.editLink'),
          permission: 'tree:update',
        },
        transfer: {
          permission: 'tree:update',
          organizationId: tree.organizationId,
          run: (organizationId) =>
            treeApi.transferTree({ treeId: tree.id, transferRequest: { organizationId } }),
          // An attached sensor moves along with the tree.
          invalidates: [...treesRoots.tree, ...queryRoots.sensor, ...taskKeys],
          texts: {
            dialogTitle: t('detail.transferDialogTitle', { number: tree.number }),
            dialogDescription: t('detail.transferDialogDescription'),
            success: t('detail.transferSuccessToast'),
            error: t('detail.transferErrorToast'),
          },
        },
      }}
    >
      <div className="mt-10 grid gap-6 md:grid-cols-2">
        <div className="flex flex-col gap-6">
          <TreeLocationCard tree={tree} />
          <ContributedDetailSections object={treeObject} id={tree.id} />
        </div>
        <div className="flex flex-col gap-6">
          <TreeSensorCard tree={tree} />
          <TreeMasterDataCard tree={tree} />
        </div>
      </div>
    </EntityDetailPage>
  )
}

export default TreeDashboard
