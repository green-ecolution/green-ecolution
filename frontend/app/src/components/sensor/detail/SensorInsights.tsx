import { Suspense } from 'react'
import type { Sensor } from '@green-ecolution/module-kit/api/backendApi'
import { useActiveModules } from '@green-ecolution/module-kit/modules/useActiveModules'

/** Every active module's insights, whatever the sensor is linked to. */
const SensorInsights = ({ sensor }: { sensor: Sensor }) => {
  const { manifests } = useActiveModules()
  return manifests.map(({ key, sensorInsights: Insights }) =>
    Insights ? (
      <Suspense key={key} fallback={null}>
        <Insights sensor={sensor} />
      </Suspense>
    ) : null,
  )
}

export default SensorInsights
