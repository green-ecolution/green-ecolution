import { queryRoots } from '@green-ecolution/module-kit/api/queries'
import { useMutation } from '@tanstack/react-query'
import { useTranslation } from 'react-i18next'
import type {
  PluginCreateRequest,
  PluginUpdateRequest,
} from '@green-ecolution/module-kit/api/backendApi'
import { pluginApi } from '@green-ecolution/module-kit/api/backendApi'
import createToast from '@green-ecolution/module-kit/hooks/createToast'
import { resolveApiError } from '@green-ecolution/module-kit/lib/apiError'
import { useInvalidateQueryRoots } from '@green-ecolution/module-kit/lib/queryInvalidation'

export interface UpdatePluginVariables {
  slug: string
  change: PluginUpdateRequest
}

export const usePluginMutations = () => {
  const invalidate = useInvalidateQueryRoots()
  const showToast = createToast()
  const { t } = useTranslation('settings')

  // The detail page reads its plugin from entityRoute loader data, which no
  // query subscription reaches — without reloadRoutes an edit only shows after
  // a full page reload. Uninstall is the exception: it navigates away, and
  // re-running the loader of the deleted plugin renders EntityNotFound first.
  const refresh = (reloadRoutes = true) => invalidate(queryRoots.plugin, { reloadRoutes })

  // A named cause such as an unconfigured proxy or a target off the allowlist
  // tells the admin what to fix; anything else keeps the generic text.
  const showFailure = (fallback: string) => (error: unknown) => {
    void resolveApiError(error).then((info) =>
      showToast(info.messageKey.startsWith('code.') ? info.message : fallback, 'error'),
    )
  }

  const installPlugin = useMutation({
    mutationFn: (pluginCreateRequest: PluginCreateRequest) =>
      pluginApi.installPlugin({ pluginCreateRequest }),
    onSuccess: () => {
      void refresh(false)
      showToast(t('plugin.detail.toast.installed'))
    },
    onError: showFailure(t('plugin.detail.toast.installFailed')),
  })

  const updatePlugin = useMutation({
    mutationFn: ({ slug, change }: UpdatePluginVariables) =>
      pluginApi.updatePlugin({ pluginSlug: slug, pluginUpdateRequest: change }),
    onSuccess: () => {
      void refresh()
      showToast(t('plugin.detail.toast.saved'))
    },
    onError: showFailure(t('plugin.detail.toast.saveFailed')),
  })

  const rotatePluginKey = useMutation({
    mutationFn: (slug: string) => pluginApi.rotatePluginKey({ pluginSlug: slug }),
    onSuccess: () => {
      void refresh()
      showToast(t('plugin.detail.toast.rotated'))
    },
    onError: () => showToast(t('plugin.detail.toast.rotateFailed'), 'error'),
  })

  const uninstallPlugin = useMutation({
    mutationFn: (slug: string) => pluginApi.uninstallPlugin({ pluginSlug: slug }),
    onSuccess: () => {
      void refresh(false)
      showToast(t('plugin.detail.toast.uninstalled'))
    },
    onError: () => showToast(t('plugin.detail.toast.uninstallFailed'), 'error'),
  })

  return { installPlugin, updatePlugin, rotatePluginKey, uninstallPlugin }
}
