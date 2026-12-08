import type { DefaultValues } from 'react-hook-form'
import { useTranslation } from 'react-i18next'
import {
  EntityFormConfig,
  useEntityForm,
} from '@green-ecolution/module-kit/hooks/form/useEntityForm'
import { useIssueTranslator } from '@green-ecolution/module-kit/lib/i18n/validation'
import { treeApi, type Tree, type TreeCreate, type TreeUpdate } from '../api/client'
import { treesRoots } from '../api/roots'
import { treeDraftResolver } from '../lib/drafts'
import { TREES, treeObject } from '../lib/targets'
import { useContributedInvalidations } from '@green-ecolution/module-kit/modules/objectContributions'
import type { TreeForm } from '../schema/treeSchema'

export const TREE_FORM = 'tree'

const toCreate = ({
  number,
  species,
  plantingYear,
  latitude,
  longitude,
  description,
}: TreeForm): TreeCreate => ({
  number,
  species,
  plantingYear,
  latitude,
  longitude,
  description,
})

const toUpdate = ({
  number,
  species,
  plantingYear,
  latitude,
  longitude,
  description,
  provider,
}: TreeForm): TreeUpdate => ({
  number,
  species,
  plantingYear,
  latitude,
  longitude,
  description,
  provider,
})

export const useTreeForm = (
  mutationType: 'create' | 'update',
  opts: { treeId?: string; initForm?: DefaultValues<TreeForm>; disableNavigationBlock?: boolean },
) => {
  const translate = useIssueTranslator(TREES)
  const { t } = useTranslation('trees')
  const taskKeys = useContributedInvalidations(treeObject)

  const treeConfig: EntityFormConfig<TreeForm, TreeForm, TreeForm, Tree> = {
    formType: TREE_FORM,
    resolver: treeDraftResolver<TreeForm>(translate),

    createFn: (body) => treeApi.createTree({ treeCreateRequest: toCreate(body) }),
    updateFn: (id, body) => treeApi.updateTree({ treeId: id, treeUpdateRequest: toUpdate(body) }),

    invalidates: [...treesRoots.tree, ...taskKeys],

    successRoute: (id) => ({
      to: '/trees/$treeId',
      params: { treeId: id },
    }),
    allowedPaths: [],
    errorModule: TREES,

    messages: {
      createLeave: t('form.createLeaveMessage'),
      updateLeave: t('form.updateLeaveMessage'),
      createSuccess: t('form.createSuccessMessage'),
      updateSuccess: t('form.updateSuccessMessage'),
    },
  }

  return useEntityForm<TreeForm, TreeForm, TreeForm, Tree>(treeConfig, mutationType, {
    entityId: opts.treeId,
    initForm: opts.initForm,
    disableNavigationBlock: opts.disableNavigationBlock,
  })
}
