import type { ComponentType } from 'react'
import { useTranslation } from 'react-i18next'
import type { PlanResponse } from '@green-ecolution/backend-client'
import type { I18nKey } from '../../modules/types'
import EntityList from '../general/EntityList'

interface StopListConfig<T> {
  useStops: (stopIds: string[]) => T[]
  getKey: (item: T) => string
  Item: ComponentType<{ item: T }>
  emptyMessage: I18nKey
}

export const defineStopList = <T,>({
  useStops,
  getKey,
  Item,
  emptyMessage,
}: StopListConfig<T>): ComponentType<{ plan: PlanResponse }> => {
  // Outside the component: the React Compiler hoists a callback that captures only
  // factory variables to module scope, where `Item` is undefined.
  const renderItem = (item: T) => <Item item={item} />

  const StopList = ({ plan }: { plan: PlanResponse }) => {
    const { i18n } = useTranslation()
    const items = useStops(plan.stops)

    return (
      <EntityList
        items={items}
        getKey={getKey}
        emptyMessage={i18n.t(emptyMessage)}
        renderItem={renderItem}
      />
    )
  }
  return StopList
}
