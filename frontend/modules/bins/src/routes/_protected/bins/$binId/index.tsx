import { useSuspenseQuery } from '@tanstack/react-query'
import { createFileRoute, getRouteApi } from '@tanstack/react-router'
import { pendingLoading } from '@green-ecolution/module-kit/lib/router'
import { binQueries } from '../../../../api/queries'
import BinDetail from '../../../../components/BinDetail'

const binRoute = getRouteApi('/_protected/bins/$binId')

export const Route = createFileRoute('/_protected/bins/$binId/')({
  pendingComponent: pendingLoading({ key: 'bins:detail.loadingLabel' }),
  component: SingleBin,
})

function SingleBin() {
  const { binId } = binRoute.useParams()
  // Live query instead of loader data, so a sensor attached meanwhile shows up.
  const { data: bin } = useSuspenseQuery({
    ...binQueries.detail(binId),
    refetchInterval: 30_000,
    refetchOnWindowFocus: true,
  })

  return (
    <div className="container mt-6">
      <BinDetail bin={bin} />
    </div>
  )
}
