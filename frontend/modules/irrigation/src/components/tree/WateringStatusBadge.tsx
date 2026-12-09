import { Badge } from '@green-ecolution/ui'
import type { TreeStateResponse } from '@green-ecolution/backend-client'
import { useWateringStatusDetails } from '../../hooks/details/useDetailsForWateringStatus'

interface WateringStatusBadgeProps {
  state?: TreeStateResponse
  loading?: boolean
}

const WateringStatusBadge = ({ state, loading }: WateringStatusBadgeProps) => {
  const getWateringStatusDetails = useWateringStatusDetails()
  if (!state) {
    return loading ? (
      <span
        aria-hidden
        data-watering-status-loading
        className="inline-block h-6 w-24 animate-pulse rounded-full bg-dark-100"
      />
    ) : null
  }

  const { color, label } = getWateringStatusDetails(state.wateringStatus)
  return (
    <Badge variant={color} data-watering-status={state.wateringStatus}>
      {label}
    </Badge>
  )
}

export default WateringStatusBadge
