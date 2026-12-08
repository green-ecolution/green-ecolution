import { FolderClosed } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import type { TreeStateResponse } from '@green-ecolution/backend-client'

interface ClusterLineProps {
  state?: TreeStateResponse
  loading?: boolean
}

type ClusterT = (key: 'unknown' | 'unassigned') => string

const clusterLabel = (state: TreeStateResponse, t: ClusterT) =>
  state.clusterName ?? (state.clusterId ? t('unknown') : t('unassigned'))

const LineSkeleton = () => (
  <span aria-hidden className="inline-block h-4 w-28 animate-pulse rounded bg-dark-100" />
)

/** Sits inside the sensor card's link, so it names the group without linking it. */
const ClusterSensorLine = ({ state, loading }: ClusterLineProps) => {
  const { t } = useTranslation('irrigation', { keyPrefix: 'tree.cluster' })
  if (!state) return loading ? <LineSkeleton /> : null

  return (
    <span className="flex items-center gap-2">
      <FolderClosed aria-hidden className="size-4" />
      <span className="sr-only">{t('srLabel')}</span>
      {clusterLabel(state, t)}
    </span>
  )
}

export const ClusterPickerLine = ({ state, loading }: ClusterLineProps) => {
  const { t } = useTranslation('irrigation', { keyPrefix: 'tree.cluster' })
  if (!state) return loading ? <LineSkeleton /> : null

  return (
    <>
      <span className="text-dark-200" aria-hidden>
        |
      </span>
      <span className="text-xs text-dark-600">
        <span className="sr-only">{t('srLabel')}</span>
        {clusterLabel(state, t)}
      </span>
    </>
  )
}

export default ClusterSensorLine
