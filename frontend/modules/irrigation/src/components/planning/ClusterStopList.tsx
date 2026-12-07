import { useSuspenseQuery } from '@tanstack/react-query'
import { defineStopList } from '@green-ecolution/module-kit/components/planning/defineStopList'
import { clusterQueries } from '../../api/queries'
import TreeclusterCard from '../general/cards/TreeclusterCard'

const ClusterStopList = defineStopList({
  useStops: (stopIds) => useSuspenseQuery(clusterQueries.stops(stopIds)).data.clusters,
  getKey: (cluster) => cluster.id,
  Item: ({ item }) => <TreeclusterCard treecluster={item} />,
  emptyMessage: 'irrigation:planning.stopList.emptyMessage',
})

export default ClusterStopList
