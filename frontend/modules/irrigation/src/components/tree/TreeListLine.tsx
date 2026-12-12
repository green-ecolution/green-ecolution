import { Droplets } from 'lucide-react'
import { format } from 'date-fns'
import { useTranslation } from 'react-i18next'
import type { TreeStateResponse } from '@green-ecolution/backend-client'
import { useDateLocale } from '@green-ecolution/module-kit/lib/i18n/useFormatters'
import ClusterSensorLine from './ClusterSensorLine'

interface TreeListLineProps {
  state?: TreeStateResponse
  loading?: boolean
}

/** Sits inside the tree card's link, so neither the group nor the date links anywhere. */
const TreeListLine = ({ state, loading }: TreeListLineProps) => {
  const { t } = useTranslation('irrigation', { keyPrefix: 'tree.listLine' })
  const dateLocale = useDateLocale()
  if (!state) return <ClusterSensorLine loading={loading} />

  return (
    <>
      <ClusterSensorLine state={state} />
      {/* Secondary fact, dropped as the card narrows so the row never wraps. */}
      <span className="hidden items-center gap-2 @min-[42rem]:flex">
        <Droplets aria-hidden className="size-4" />
        <span className="sr-only">{t('lastWateredSrLabel')}</span>
        {state.lastWatered
          ? format(new Date(state.lastWatered), 'dd.MM.yyyy', { locale: dateLocale })
          : t('lastWateredNever')}
      </span>
    </>
  )
}

export default TreeListLine
