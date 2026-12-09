import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
  ListCard,
  ListCardDescription,
  ListCardStatus,
  ListCardTitle,
} from '@green-ecolution/ui'
import { Link } from '@tanstack/react-router'
import { useQuery } from '@tanstack/react-query'
import { useTranslation } from 'react-i18next'
import type { TreeStateResponse } from '@green-ecolution/backend-client'
import { clusterQueries } from '../../api/queries'
import { useWateringStatusDetails } from '../../hooks/details/useDetailsForWateringStatus'

interface TreeClusterCardProps {
  state: TreeStateResponse
}

const TreeClusterCard = ({ state }: TreeClusterCardProps) => {
  const { t } = useTranslation('irrigation', { keyPrefix: 'tree.clusterCard' })
  const getWateringStatusDetails = useWateringStatusDetails()
  const clusterId = state.clusterId ?? ''
  const { data: cluster } = useQuery({ ...clusterQueries.detail(clusterId), enabled: !!clusterId })
  const clusterStatus = cluster ? getWateringStatusDetails(cluster.wateringStatus) : null
  const treeStatus = getWateringStatusDetails(state.wateringStatus)
  const deviates = cluster ? cluster.wateringStatus !== state.wateringStatus : false

  return (
    <Card variant="outlined">
      <CardHeader>
        <CardTitle>{t('title')}</CardTitle>
      </CardHeader>
      <CardContent className="flex flex-col gap-3">
        {state.clusterId ? (
          <>
            <ListCard asChild size="compact">
              <Link to="/irrigation/clusters/$clusterId" params={{ clusterId: state.clusterId }}>
                {clusterStatus && <ListCardStatus status={clusterStatus.color} />}
                <div className="min-w-0 flex-1">
                  <ListCardTitle>{cluster?.name ?? state.clusterName}</ListCardTitle>
                  {cluster && clusterStatus && (
                    <ListCardDescription>
                      {clusterStatus.label} · {t('treeCount', { count: cluster.trees.length })} ·{' '}
                      {cluster.region?.name ?? t('noRegion')}
                    </ListCardDescription>
                  )}
                </div>
              </Link>
            </ListCard>
            {deviates && (
              <p className="text-sm text-muted-foreground">
                {t('deviatesNote', { status: treeStatus.label })}
              </p>
            )}
          </>
        ) : (
          <p className="text-sm text-muted-foreground">{t('noClusterNote')}</p>
        )}
      </CardContent>
    </Card>
  )
}

export default TreeClusterCard
