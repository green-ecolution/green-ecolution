import TreeClusterDashboard from '../../../../components/treecluster/TreeClusterDashboard'
import { clusterQueries } from '../../../../api/queries'
import { withSensors } from '../../../../api/clusterMembers'
import { pendingLoading } from '@green-ecolution/module-kit/lib/router'
import { useSuspenseQuery } from '@tanstack/react-query'
import { createFileRoute, getRouteApi } from '@tanstack/react-router'

const treeclusterRoute = getRouteApi('/_protected/treecluster/$treeclusterId')

export const Route = createFileRoute('/_protected/treecluster/$treeclusterId/')({
  component: SingleTreecluster,
  pendingComponent: pendingLoading({ key: 'treecluster:detail.loadingLabel' }),
})

// Live queries instead of loader data: cluster status and sensor readings change
// via MQTT and must keep polling.
const LIVE = { refetchInterval: 30_000, refetchOnWindowFocus: true } as const

function SingleTreecluster() {
  const { treeclusterId } = treeclusterRoute.useParams()
  const { data: treecluster } = useSuspenseQuery({
    ...clusterQueries.detail(treeclusterId),
    ...LIVE,
  })
  const { data: sensors } = useSuspenseQuery({ ...clusterQueries.sensors(treeclusterId), ...LIVE })

  return (
    <div className="container mt-6">
      <TreeClusterDashboard
        treecluster={treecluster}
        members={withSensors(treecluster.trees, sensors)}
      />
    </div>
  )
}
