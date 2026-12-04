import { getAuthSession } from '@green-ecolution/module-kit/lib/auth/session'
import { pendingLoading } from '@green-ecolution/module-kit/lib/router'
import { createFileRoute, getRouteApi } from '@tanstack/react-router'
import VehicleUpdate from '@/components/vehicle/VehicleUpdate'

const vehicleFormRoute = getRouteApi('/_protected/vehicles/_formular/$vehicleId')

export const Route = createFileRoute('/_protected/vehicles/_formular/$vehicleId/edit/')({
  component: EditVehicle,
  pendingComponent: pendingLoading({ key: 'vehicle:detail.loadingLabel' }),
  loader: async () => {
    if (!(await getAuthSession().isAuthenticated())) return
  },
})

function EditVehicle() {
  const { vehicle } = vehicleFormRoute.useLoaderData()

  return (
    <div className="container mt-6">
      <VehicleUpdate vehicleId={vehicle.id.toString()} />
    </div>
  )
}
