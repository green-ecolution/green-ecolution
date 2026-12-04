import { Suspense } from 'react'
import { Link } from '@tanstack/react-router'
import { useTranslation } from 'react-i18next'
import { useQuery } from '@tanstack/react-query'
import { userQueries } from '@green-ecolution/module-kit/api/queries'
import MapPreview from '@green-ecolution/module-kit/components/map-gl/MapPreview'
import { satisfies } from '@green-ecolution/module-kit/lib/auth/permissions'
import { usePermissions } from '@green-ecolution/module-kit/lib/auth/usePermissions'
import { DEFAULT_OPEN_ZOOM, MAP_DEFAULT_CENTER } from '@green-ecolution/module-kit/lib/mapConfig'
import type { ModuleMap } from '@green-ecolution/module-kit/modules/types'
import { useActiveModules } from '@green-ecolution/module-kit/modules/useActiveModules'
import { SectionBoundary } from './SectionBoundary'

interface PreviewLayer {
  key: string
  Layer: NonNullable<ModuleMap['PreviewLayer']>
}

const mapPlaceholder = <div className="size-full rounded-2xl border border-dark-100 bg-dark-50" />

// Not `useMapView`: it suspends and throws, and a failed map view must not take the page down.
const MapCanvas = ({ layers }: { layers: PreviewLayer[] }) => {
  const { t } = useTranslation('dashboard')
  const { data, isPending } = useQuery(userQueries.mapView())
  if (isPending) return mapPlaceholder

  const [lat, lng] = data?.center ?? MAP_DEFAULT_CENTER
  return (
    <MapPreview
      center={[lng, lat]}
      zoom={data?.minZoom ?? DEFAULT_OPEN_ZOOM}
      interactive={false}
      ariaLabel={t('map.previewLabel')}
      className="h-full"
    >
      {layers.map(({ key, Layer }) => (
        <SectionBoundary key={key} fallback={null}>
          <Suspense fallback={null}>
            <Layer />
          </Suspense>
        </SectionBoundary>
      ))}
    </MapPreview>
  )
}

/** A still map of the user's area with every active module's preview layer; a click opens `/map`. */
const SituationMap = () => {
  const { t } = useTranslation('dashboard')
  const { manifests } = useActiveModules()
  const permissions = usePermissions()
  const maps = manifests.filter(({ map }) => map && satisfies(permissions, map.permissions))
  if (maps.length === 0) return null

  const layers = maps.flatMap(({ key, map }) =>
    map?.PreviewLayer ? [{ key, Layer: map.PreviewLayer }] : [],
  )

  return (
    <section aria-labelledby="dashboard-map" className="flex min-w-0 flex-col gap-3">
      <div className="flex items-baseline justify-between gap-3">
        <h2 id="dashboard-map" className="font-lato text-xl font-bold text-dark lg:text-2xl">
          {t('map.title')}
        </h2>
        <Link
          to="/map"
          className="inline-flex min-h-11 items-center rounded-md text-sm font-semibold text-green-dark hover:underline focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2"
        >
          {t('map.open')}
        </Link>
      </div>
      <div className="relative h-56 lg:h-[35rem]">
        <SectionBoundary fallback={mapPlaceholder}>
          <MapCanvas layers={layers} />
        </SectionBoundary>
        {/* Over the map rather than around it: the map's attribution links must not nest in a link. */}
        <Link
          to="/map"
          aria-label={t('map.openLarge')}
          className="absolute inset-0 rounded-2xl focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2"
        />
      </div>
    </section>
  )
}

export default SituationMap
