import { useSuspenseQuery } from '@tanstack/react-query'
import { defineStopList } from '@green-ecolution/module-kit/components/planning/defineStopList'
import { wasteBinQueries } from '../../api/queries'
import WasteBinCard from '../WasteBinCard'

const BinStopList = defineStopList({
  useStops: (stopIds) => useSuspenseQuery(wasteBinQueries.byIds(stopIds)).data,
  getKey: (bin) => bin.id,
  Item: ({ item }) => <WasteBinCard bin={item} />,
  emptyMessage: 'waste:planning.stopList.emptyMessage',
})

export default BinStopList
