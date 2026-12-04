import { useMutation } from '@tanstack/react-query'
import { useTranslation } from 'react-i18next'
import type { StartPointRequest } from '@green-ecolution/module-kit/api/backendApi'
import { routingApi } from '@green-ecolution/module-kit/api/backendApi'
import { queryRoots } from '@green-ecolution/module-kit/api/queries'
import createToast from '@green-ecolution/module-kit/hooks/createToast'
import { resolveApiError } from '@green-ecolution/module-kit/lib/apiError'
import { useInvalidateQueryRoots } from '@green-ecolution/module-kit/lib/queryInvalidation'

export interface UpdateStationVariables {
  id: string
  body: StartPointRequest
}

export interface TransferStationVariables {
  id: string
  organizationId: string
}

export const useStationMutations = () => {
  const invalidate = useInvalidateQueryRoots()
  const showToast = createToast()
  const { t } = useTranslation('settings')

  const refresh = () => invalidate(queryRoots.startPoint)

  // Refusals such as deleting the default station carry their own explanation.
  const showFailure = (error: unknown) => {
    void resolveApiError(error).then((info) =>
      showToast(info.message || t('stations.toast.failed'), 'error'),
    )
  }

  const create = useMutation({
    mutationFn: (startPointRequest: StartPointRequest) =>
      routingApi.createStartPoint({ startPointRequest }),
    onSuccess: () => {
      void refresh()
      showToast(t('stations.toast.created'))
    },
    onError: showFailure,
  })

  const update = useMutation({
    mutationFn: ({ id, body }: UpdateStationVariables) =>
      routingApi.updateStartPoint({ startPointId: id, startPointRequest: body }),
    onSuccess: () => {
      void refresh()
      showToast(t('stations.toast.updated'))
    },
    onError: showFailure,
  })

  const remove = useMutation({
    mutationFn: (id: string) => routingApi.deleteStartPoint({ startPointId: id }),
    onSuccess: () => {
      void refresh()
      showToast(t('stations.toast.deleted'))
    },
    onError: showFailure,
  })

  const setDefault = useMutation({
    mutationFn: (id: string) => routingApi.setDefaultStartPoint({ startPointId: id }),
    onSuccess: () => {
      void refresh()
      showToast(t('stations.toast.defaultSet'))
    },
    onError: showFailure,
  })

  const transfer = useMutation({
    mutationFn: ({ id, organizationId }: TransferStationVariables) =>
      routingApi.transferStartPoint({ startPointId: id, transferRequest: { organizationId } }),
    onSuccess: () => {
      void refresh()
      showToast(t('stations.toast.moved'))
    },
    onError: showFailure,
  })

  return { create, update, remove, setDefault, transfer }
}
