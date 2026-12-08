import { treeQueries } from '../../../../api/queries'
import TreeDashboard from '../../../../components/tree/TreeDashboard'
import { pendingLoading } from '@green-ecolution/module-kit/lib/router'
import { useSuspenseQuery } from '@tanstack/react-query'
import { createFileRoute, getRouteApi } from '@tanstack/react-router'

const treeRoute = getRouteApi('/_protected/trees/$treeId')

export const Route = createFileRoute('/_protected/trees/$treeId/')({
  pendingComponent: pendingLoading({ key: 'trees:detail.loadingLabel' }),
  component: SingleTree,
})

function SingleTree() {
  const { treeId } = treeRoute.useParams()
  // Live query instead of loader data: the sensor readings arrive via MQTT and must keep polling.
  const { data: tree } = useSuspenseQuery({
    ...treeQueries.detail(treeId),
    refetchInterval: 30_000,
    refetchOnWindowFocus: true,
  })

  return (
    <div className="container mt-6">
      <TreeDashboard tree={tree} />
    </div>
  )
}
