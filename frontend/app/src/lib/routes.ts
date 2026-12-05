import { sensorQueries, vehicleQueries } from '@green-ecolution/module-kit/api/queries'
import { entityRoutes } from '@green-ecolution/module-kit/lib/entityRoutes'

const vehicleEntity = {
  key: 'vehicle',
  query: vehicleQueries.detail,
  idParam: 'vehicleId',
  notFound: {
    entityName: { key: 'vehicle:entity.name' },
    backTo: '/vehicles',
    backLabel: { key: 'vehicle:detail.notFoundBackLabel' },
  },
} as const

const vehicleCrumbs = {
  list: 'navigation:crumb.vehicles',
  create: 'navigation:crumb.vehicleNew',
  edit: 'navigation:crumb.vehicleEdit',
} as const

export const vehicleRoutes = entityRoutes({
  resource: 'vehicle',
  crumbs: vehicleCrumbs,
  entity: {
    ...vehicleEntity,
    title: (vehicle) => ({
      titleKey: 'vehicle:detail.title',
      params: { numberPlate: vehicle.numberPlate },
    }),
  },
})

// The form layout shares the detail's query but titles its crumb for the edit page.
export const vehicleFormRoutes = entityRoutes({
  resource: 'vehicle',
  crumbs: vehicleCrumbs,
  entity: {
    ...vehicleEntity,
    title: (vehicle) => ({
      titleKey: 'vehicle:update.crumbTitle',
      params: { numberPlate: vehicle.numberPlate },
    }),
  },
})

export const sensorRoutes = entityRoutes({
  resource: 'sensor',
  crumbs: { list: 'navigation:crumb.sensors', create: 'navigation:crumb.sensorActivate' },
  entity: {
    key: 'sensor',
    query: sensorQueries.detail,
    idParam: 'sensorId',
    title: (sensor) => ({ titleKey: 'sensor:detail.title', params: { id: sensor.id } }),
    notFound: {
      entityName: { key: 'sensor:entity.name' },
      backTo: '/sensors',
      backLabel: { key: 'sensor:detail.notFoundBackLabel' },
    },
  },
})
