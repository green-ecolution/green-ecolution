import { vehicleQueries } from '@green-ecolution/module-kit/api/queries'
import { entityRoute } from '@green-ecolution/module-kit/lib/router'
import { createFileRoute } from '@tanstack/react-router'

export const Route = createFileRoute('/_protected/vehicles/_formular/$vehicleId')(
  entityRoute({
    key: 'vehicle',
    query: vehicleQueries.detail,
    idParam: 'vehicleId',
    title: (vehicle) => ({
      titleKey: 'vehicle:update.crumbTitle',
      params: { numberPlate: vehicle.numberPlate },
    }),
    notFound: {
      entityName: { key: 'vehicle:entity.name' },
      backTo: '/vehicles',
      backLabel: { key: 'vehicle:detail.notFoundBackLabel' },
    },
  }),
)
