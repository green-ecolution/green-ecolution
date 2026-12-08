import { CLUSTER_FORM } from './formTypes'
import { treesRoots } from '@green-ecolution/module-trees/public'
import { irrigationRoots } from '../../api/queries'
import type { TreeCluster, TreeClusterCreate, TreeClusterUpdate } from '../../api/client'
import { clusterApi } from '../../api/client'
import { useIssueTranslator } from '@green-ecolution/module-kit/lib/i18n/validation'
import { IRRIGATION } from '../../lib/targets'
import { TreeclusterForm } from '../../schema/treeclusterSchema'
import { clusterDraftResolver } from '../../lib/drafts'
import { DefaultValues } from 'react-hook-form'
import { useTranslation } from 'react-i18next'
import {
  EntityFormConfig,
  useEntityForm,
} from '@green-ecolution/module-kit/hooks/form/useEntityForm'

export const useTreeClusterForm = (
  mutationType: 'create' | 'update',
  opts: {
    clusterId?: string
    initForm?: DefaultValues<TreeclusterForm>
    disableNavigationBlock?: boolean
  },
) => {
  const translate = useIssueTranslator(IRRIGATION)
  const { t } = useTranslation('treecluster')

  const treeClusterConfig: EntityFormConfig<
    TreeclusterForm,
    TreeClusterCreate,
    TreeClusterUpdate,
    TreeCluster
  > = {
    formType: CLUSTER_FORM,
    resolver: clusterDraftResolver<TreeclusterForm>(translate),

    createFn: (body) => clusterApi.createCluster({ treeClusterCreateRequest: body }),
    updateFn: (id, body) =>
      clusterApi.updateCluster({ clusterId: id, treeClusterUpdateRequest: body }),

    // Tree too: replacing the cluster's trees changes their cluster membership.
    invalidates: [...irrigationRoots.cluster, ...treesRoots.tree],

    successRoute: (id) => ({
      to: '/treecluster/$treeclusterId',
      params: { treeclusterId: id.toString() },
    }),
    replaceOnSuccess: true,
    allowedPaths: [],

    messages: {
      createLeave: t('form.createLeaveMessage'),
      updateLeave: t('form.updateLeaveMessage'),
      createSuccess: t('form.createSuccessMessage'),
      updateSuccess: t('form.updateSuccessMessage'),
    },
  }

  return useEntityForm<TreeclusterForm, TreeClusterCreate, TreeClusterUpdate, TreeCluster>(
    treeClusterConfig,
    mutationType,
    {
      entityId: opts.clusterId,
      initForm: opts.initForm,
      disableNavigationBlock: opts.disableNavigationBlock,
    },
  )
}
